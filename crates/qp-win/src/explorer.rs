//! Asks the shell which items are selected in the Explorer view in front, and
//! moves that selection.
//!
//! These calls cross into `explorer.exe` and can block, so they must never run
//! on the keyboard hook thread.

use std::marker::PhantomData;

use windows::Win32::Foundation::{ERROR_NOT_FOUND, HWND};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize, IDataObject, IServiceProvider,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    IFolderView, IShellBrowser, IShellItem, IShellItemArray, IShellView, IShellWindows,
    SHCreateShellItemArrayFromDataObject, SID_STopLevelBrowser, SIGDN, SIGDN_FILESYSPATH,
    SIGDN_NORMALDISPLAY, SVGIO_ALLVIEW, SVGIO_SELECTION, SVSI_DESELECTOTHERS, SVSI_ENSUREVISIBLE,
    SVSI_FOCUSED, SVSI_SELECT, SWC_DESKTOP, SWFO_NEEDDISPATCH, ShellWindows,
};
use windows::Win32::UI::WindowsAndMessaging::FindWindowExW;
use windows::core::{Interface, PCWSTR, PWSTR, w};

use crate::focus;
use crate::focus_info::{FocusInfo, Surface};
use crate::views::{self, Match, PickError};

/// How many selected items are described.
const MAX_ITEMS: u32 = 5;

#[derive(Debug)]
pub enum Error {
    /// A shell call failed; `step` says which.
    Shell {
        step: &'static str,
        source: windows::core::Error,
    },
    NotExplorer,
    NoView {
        reason: PickError,
        foreground: isize,
        active_tab: Option<isize>,
        windows: Vec<String>,
    },
    NothingToSelect,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Shell { step, source } => write!(f, "{step} failed: {source}"),
            Self::NotExplorer => f.write_str("neither Explorer nor the desktop is in front"),
            Self::NoView {
                reason,
                foreground,
                active_tab,
                windows,
            } => write!(
                f,
                "no shell view matched ({reason:?}); foreground 0x{foreground:X}, \
                 active tab {active_tab:X?}, open views: [{}]",
                windows.join(", ")
            ),
            Self::NothingToSelect => f.write_str("there is no item in that direction"),
        }
    }
}

impl std::error::Error for Error {}

fn step<T>(step: &'static str, result: windows::core::Result<T>) -> Result<T, Error> {
    result.map_err(|source| Error::Shell { step, source })
}

/// Keeps COM initialised on the current thread.
#[derive(Debug)]
pub struct Apartment(PhantomData<*const ()>);

impl Apartment {
    /// Joins a single-threaded apartment. The thread must keep processing
    /// window messages while it holds this.
    pub fn enter() -> Result<Self, Error> {
        // SAFETY: the matching `CoUninitialize` runs on this thread, because
        // the guard cannot be sent to another one.
        let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        step("CoInitializeEx", result.ok())?;
        Ok(Self(PhantomData))
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: balances the successful `CoInitializeEx` in `enter`.
        unsafe { CoUninitialize() };
    }
}

/// The shell view the user is looking at. It cannot outlive the apartment.
#[derive(Debug)]
pub struct ActiveView<'a> {
    view: IShellView,
    /// How it was identified; `None` for the desktop.
    pub matched: Option<Match>,
    apartment: PhantomData<&'a Apartment>,
}

/// Finds the view behind the focus state captured at the key press.
pub fn active_view<'a>(
    _apartment: &'a Apartment,
    focus: &FocusInfo,
) -> Result<ActiveView<'a>, Error> {
    // SAFETY: COM is initialised on this thread (`_apartment`).
    let shell: windows::core::Result<IShellWindows> =
        unsafe { CoCreateInstance(&ShellWindows, None, CLSCTX_ALL) };
    let shell = step("creating ShellWindows", shell)?;

    let (browser, matched) = match focus.surface() {
        Surface::Explorer => {
            let (browser, matched) = explorer_browser(&shell, focus.foreground)?;
            (browser, Some(matched))
        }
        Surface::Desktop => (desktop_browser(&shell)?, None),
        Surface::Other => return Err(Error::NotExplorer),
    };
    // SAFETY: `browser` is a live interface obtained on this thread.
    let view = unsafe { browser.QueryActiveShellView() };
    Ok(ActiveView {
        view: step("QueryActiveShellView", view)?,
        matched,
        apartment: PhantomData,
    })
}

fn explorer_browser(
    shell: &IShellWindows,
    foreground: isize,
) -> Result<(IShellBrowser, Match), Error> {
    let window = HWND(foreground as *mut _);
    // The first tab child of a Windows 11 Explorer window is the active tab.
    // SAFETY: the class name is a static, null-terminated string.
    let tab = unsafe {
        FindWindowExW(
            Some(window),
            None,
            w!("ShellTabWindowClass"),
            PCWSTR::null(),
        )
    }
    .ok()
    .map(|tab| tab.0 as isize);

    // SAFETY: `shell` is a live interface obtained on this thread.
    let count = step("counting shell windows", unsafe { shell.Count() })?;
    let mut browsers = Vec::new();
    let mut handles = Vec::new();
    for index in 0..count {
        // SAFETY: as above; the index is passed as a VT_I4 variant.
        let item = unsafe { shell.Item(&VARIANT::from(index)) };
        // Entries can vanish while we iterate, so a failure skips that entry.
        let Ok(browser) = item.and_then(|item| top_level_browser(&item)) else {
            continue;
        };
        // SAFETY: `browser` is a live interface obtained on this thread.
        let Ok(handle) = (unsafe { browser.GetWindow() }) else {
            continue;
        };
        handles.push(handle.0 as isize);
        browsers.push(browser);
    }

    match views::pick_view(&handles, foreground, tab) {
        Ok((index, matched)) => Ok((browsers.swap_remove(index), matched)),
        Err(reason) => Err(Error::NoView {
            reason,
            foreground,
            active_tab: tab,
            windows: handles
                .iter()
                .map(|&handle| {
                    let class = focus::class_name(HWND(handle as *mut _));
                    format!("0x{handle:X} {}", class.as_str())
                })
                .collect(),
        }),
    }
}

fn desktop_browser(shell: &IShellWindows) -> Result<IShellBrowser, Error> {
    let desktop = VARIANT::from(0i32); // CSIDL_DESKTOP
    let empty = VARIANT::default();
    let mut window = 0i32;
    // SAFETY: both variants and the output integer outlive the call.
    let dispatch = unsafe {
        shell.FindWindowSW(
            &desktop,
            &empty,
            SWC_DESKTOP,
            &mut window,
            SWFO_NEEDDISPATCH,
        )
    };
    let dispatch = step("finding the desktop", dispatch)?;
    step("desktop browser", top_level_browser(&dispatch))
}

fn top_level_browser(object: &impl Interface) -> windows::core::Result<IShellBrowser> {
    let provider: IServiceProvider = object.cast()?;
    // SAFETY: `provider` is a live interface; the service id is a constant.
    unsafe { provider.QueryService(&SID_STopLevelBrowser) }
}

#[derive(Debug)]
pub struct Item {
    pub name: String,
    /// `None` for items that are not files, such as entries inside a zip.
    pub path: Option<String>,
}

#[derive(Debug)]
pub struct Selection {
    pub total: u32,
    /// The first few selected items.
    pub items: Vec<Item>,
}

impl ActiveView<'_> {
    /// Selection through `IFolderView::Items`.
    pub fn selection_from_folder_view(&self) -> Result<Selection, Error> {
        let folder: IFolderView = step("IFolderView", self.view.cast())?;
        // SAFETY: `folder` is a live interface obtained on this thread.
        let items: windows::core::Result<IShellItemArray> =
            unsafe { folder.Items(SVGIO_SELECTION) };
        describe(&step("IFolderView::Items", items)?)
    }

    /// Selection through the data object that drag and drop would use.
    pub fn selection_from_data_object(&self) -> Result<Selection, Error> {
        // SAFETY: the view is a live interface obtained on this thread.
        let data: windows::core::Result<IDataObject> =
            unsafe { self.view.GetItemObject(SVGIO_SELECTION) };
        let data = step("IShellView::GetItemObject", data)?;
        // SAFETY: `data` is a live data object.
        let items: windows::core::Result<IShellItemArray> =
            unsafe { SHCreateShellItemArrayFromDataObject(&data) };
        describe(&step("SHCreateShellItemArrayFromDataObject", items)?)
    }

    /// Selects the neighbouring item in the order the view shows.
    ///
    /// Returns the old index, the new index and the number of items.
    pub fn select_neighbour(&self, forward: bool) -> Result<(i32, i32, i32), Error> {
        let folder: IFolderView = step("IFolderView", self.view.cast())?;
        // SAFETY: `folder` is a live interface obtained on this thread.
        let count = step("ItemCount", unsafe { folder.ItemCount(SVGIO_ALLVIEW) })?;
        // SAFETY: as above. Failure means that no item has focus.
        let focused = unsafe { folder.GetFocusedItem() }.unwrap_or(-1);
        let target = views::neighbour(focused, count, forward).ok_or(Error::NothingToSelect)?;
        let flags = SVSI_SELECT.0 | SVSI_DESELECTOTHERS.0 | SVSI_ENSUREVISIBLE.0 | SVSI_FOCUSED.0;
        // SAFETY: as above; `target` is within the item count.
        let selected = unsafe { folder.SelectItem(target, flags as u32) };
        step("SelectItem", selected)?;
        Ok((focused, target, count))
    }
}

impl ActiveView<'_> {
    /// The first selected item, or `None` when nothing is selected.
    pub fn first_selected(&self) -> Result<Option<Item>, Error> {
        // Either method can fail for unusual views, so try both.
        let selection = self
            .selection_from_folder_view()
            .or_else(|_| self.selection_from_data_object());
        match selection {
            Ok(selection) => Ok(selection.items.into_iter().next()),
            // The shell answers "not found", not with an empty list.
            Err(Error::Shell { source, .. }) if source.code() == ERROR_NOT_FOUND.to_hresult() => {
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }
}

fn describe(array: &IShellItemArray) -> Result<Selection, Error> {
    // SAFETY: `array` is a live interface obtained on this thread.
    let total = step("counting the selection", unsafe { array.GetCount() })?;
    let mut items = Vec::new();
    for index in 0..total.min(MAX_ITEMS) {
        // SAFETY: as above; the index is below the count.
        let item = step("reading a selected item", unsafe { array.GetItemAt(index) })?;
        items.push(Item {
            name: step("item name", display_name(&item, SIGDN_NORMALDISPLAY))?,
            path: display_name(&item, SIGDN_FILESYSPATH).ok(),
        });
    }
    Ok(Selection { total, items })
}

fn display_name(item: &IShellItem, form: SIGDN) -> windows::core::Result<String> {
    // SAFETY: `item` is a live interface obtained on this thread.
    let text: PWSTR = unsafe { item.GetDisplayName(form) }?;
    // SAFETY: on success the shell returns a null-terminated string.
    let units = unsafe { text.as_wide() };
    // File names may contain unpaired surrogates; show them as replacements.
    let owned = String::from_utf16_lossy(units);
    // SAFETY: the shell allocated the string for us to free, and `units` is not
    // used after this point.
    unsafe { CoTaskMemFree(Some(text.0.cast_const().cast())) };
    Ok(owned)
}
