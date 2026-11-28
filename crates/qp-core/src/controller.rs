//! The behaviour of the preview: what happens on each key, click and timer.
//!
//! Everything that touches Windows or the webview goes through [`Platform`], so
//! this logic is tested on any machine.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::preview::{self, Description, View};

/// How often a visible preview checks whether the selection moved. Nothing is
/// checked while the preview is hidden.
pub const FOLLOW_INTERVAL: Duration = Duration::from_millis(200);
/// The window appears after this long even if the interface has not reported
/// that its content is ready.
pub const SHOW_DEADLINE: Duration = Duration::from_millis(600);

/// A selected item as the file manager reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Path(PathBuf),
    /// Something without a file-system path, such as an entry inside a zip.
    Virtual(String),
}

/// What the interface is asked to display.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Content {
    Item(Description),
    Welcome {
        /// Why the shortcut does not work, if it does not.
        problem: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// Identifies this preview; the only handle the interface gets to the file.
    pub token: String,
    pub content: Content,
    /// The file to serve under `token`, if its content is shown.
    pub file: Option<PathBuf>,
}

pub trait Platform {
    /// Identifies the file-manager window a request came from.
    type Origin: Clone;

    fn selected(&mut self, origin: &Self::Origin) -> Result<Option<Item>, String>;
    fn select_neighbour(&mut self, origin: &Self::Origin, forward: bool) -> Result<(), String>;
    /// Sends new content to the interface.
    fn present(&mut self, preview: &Preview);
    /// Shows or re-places the window to fit `content` pixels.
    fn show(&mut self, origin: Option<&Self::Origin>, content: Option<(u32, u32)>, activate: bool);
    /// Hides the window and releases its content.
    fn hide(&mut self, origin: Option<&Self::Origin>);
    fn open(&mut self, path: &std::path::Path) -> Result<(), String>;
    /// Tells the keyboard hook whether Esc and the arrows belong to us.
    fn set_following(&mut self, following: bool);
    fn new_token(&mut self) -> String;
    fn warn(&mut self, message: &str);
}

#[derive(Debug, Clone)]
pub enum Event<O> {
    /// Space in the file list.
    Toggle(O),
    /// Left or Right in the file list.
    StepFrom(O, bool),
    /// Left or Right in the preview window.
    Step(bool),
    Close,
    /// The interface loaded the content; `size` is the picture's size.
    Ready {
        token: String,
        size: Option<(u32, u32)>,
    },
    /// Preview one file, from the command line.
    OpenPath(PathBuf),
    Welcome {
        problem: Option<String>,
    },
    /// Open the previewed file with its default application.
    OpenCurrent,
    /// Time passed; see [`Controller::next_wake`].
    Tick,
}

#[derive(Debug)]
struct Current<O> {
    token: String,
    /// `None` for the welcome screen and command-line previews.
    origin: Option<O>,
    item: Option<Item>,
    can_open: bool,
    shown: bool,
    /// Whether showing the window gives it the keyboard.
    activate: bool,
    show_by: Instant,
    follow_at: Instant,
}

#[derive(Debug)]
pub struct Controller<P: Platform> {
    platform: P,
    current: Option<Current<P::Origin>>,
}

impl<P: Platform> Controller<P> {
    pub fn new(platform: P) -> Self {
        Self {
            platform,
            current: None,
        }
    }

    /// How long to wait for the next event before sending [`Event::Tick`].
    /// `None` means there is nothing to do until an event arrives.
    pub fn next_wake(&self, now: Instant) -> Option<Duration> {
        let current = self.current.as_ref()?;
        let show = (!current.shown).then_some(current.show_by);
        let follow = current.origin.is_some().then_some(current.follow_at);
        show.into_iter()
            .chain(follow)
            .min()
            .map(|at| at.saturating_duration_since(now))
    }

    pub fn handle(&mut self, event: Event<P::Origin>, now: Instant) {
        match event {
            Event::Toggle(origin) => {
                if self.is_following() {
                    self.close();
                } else {
                    self.open_selection(origin, now);
                }
            }
            Event::StepFrom(origin, forward) => {
                if self.is_following() {
                    self.step(origin, forward, now);
                }
            }
            Event::Step(forward) => {
                if let Some(origin) = self.current.as_ref().and_then(|c| c.origin.clone()) {
                    self.step(origin, forward, now);
                }
            }
            Event::Close => self.close(),
            Event::Ready { token, size } => {
                // A late report about earlier content is ignored.
                if let Some(current) = self.current.as_mut().filter(|c| c.token == token) {
                    current.shown = true;
                    self.platform
                        .show(current.origin.as_ref(), size, current.activate);
                    // Later resizes must not take the keyboard again.
                    current.activate = false;
                }
            }
            Event::OpenPath(path) => {
                self.present_item(Item::Path(path), None, true, now);
            }
            Event::Welcome { problem } => {
                self.present(Content::Welcome { problem }, None, None, None, true, now);
            }
            Event::OpenCurrent => self.open_current(),
            Event::Tick => self.tick(now),
        }
        let following = self.is_following();
        self.platform.set_following(following);
    }

    fn is_following(&self) -> bool {
        self.current.as_ref().is_some_and(|c| c.origin.is_some())
    }

    fn open_selection(&mut self, origin: P::Origin, now: Instant) {
        match self.platform.selected(&origin) {
            Ok(Some(item)) => self.present_item(item, Some(origin), false, now),
            Ok(None) => {}
            Err(error) => self.platform.warn(&error),
        }
    }

    fn step(&mut self, origin: P::Origin, forward: bool, now: Instant) {
        if let Err(error) = self.platform.select_neighbour(&origin, forward) {
            self.platform.warn(&error);
        }
        if let Some(current) = self.current.as_mut() {
            current.origin = Some(origin);
        }
        self.refresh(now);
    }

    /// Re-reads the selection and shows it if it changed.
    fn refresh(&mut self, now: Instant) {
        let Some(current) = self.current.as_mut() else {
            return;
        };
        let Some(origin) = current.origin.clone() else {
            return;
        };
        current.follow_at = now + FOLLOW_INTERVAL;
        match self.platform.selected(&origin) {
            Ok(Some(item)) if current.item.as_ref() != Some(&item) => {
                self.present_item(item, Some(origin), false, now);
            }
            // Nothing selected, or the window is busy or gone: keep showing
            // what we have. This runs often, so failures are not reported.
            Ok(_) | Err(_) => {}
        }
    }

    fn present_item(
        &mut self,
        item: Item,
        origin: Option<P::Origin>,
        activate: bool,
        now: Instant,
    ) {
        let (description, file) = match &item {
            Item::Path(path) => {
                let description = preview::describe(path);
                // Only content with a type is shown, so only that is served.
                let file = description.mime.is_some().then(|| path.clone());
                (description, file)
            }
            Item::Virtual(name) => (virtual_item(name), None),
        };
        self.present(
            Content::Item(description),
            file,
            origin,
            Some(item),
            activate,
            now,
        );
    }

    fn present(
        &mut self,
        content: Content,
        file: Option<PathBuf>,
        origin: Option<P::Origin>,
        item: Option<Item>,
        activate: bool,
        now: Instant,
    ) {
        let token = self.platform.new_token();
        let can_open = matches!(&content, Content::Item(d) if d.can_open);
        // A window that is already up stays up while its content changes.
        let shown = self.current.as_ref().is_some_and(|c| c.shown);
        self.platform.present(&Preview {
            token: token.clone(),
            content,
            file,
        });
        self.current = Some(Current {
            token,
            origin,
            item,
            can_open,
            shown,
            activate,
            show_by: now + SHOW_DEADLINE,
            follow_at: now + FOLLOW_INTERVAL,
        });
    }

    fn tick(&mut self, now: Instant) {
        let Some(current) = self.current.as_mut() else {
            return;
        };
        if !current.shown && now >= current.show_by {
            current.shown = true;
            self.platform
                .show(current.origin.as_ref(), None, current.activate);
        }
        if current.origin.is_some() && now >= current.follow_at {
            self.refresh(now);
        }
    }

    fn open_current(&mut self) {
        let Some(current) = self.current.as_ref() else {
            return;
        };
        if let (true, Some(Item::Path(path))) = (current.can_open, current.item.clone()) {
            match self.platform.open(&path) {
                Ok(()) => self.close(),
                Err(error) => self.platform.warn(&error),
            }
        }
    }

    fn close(&mut self) {
        if let Some(current) = self.current.take() {
            self.platform.hide(current.origin.as_ref());
        }
    }
}

fn virtual_item(name: &str) -> Description {
    Description {
        name: name.to_owned(),
        extension: String::new(),
        view: View::File,
        mime: None,
        text_format: None,
        size_bytes: None,
        modified_ms: None,
        created_ms: None,
        location: String::new(),
        note: Some("This item is not a file on disk, so it cannot be previewed.".into()),
        can_open: false,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;
    use crate::testing::TempDir;

    /// A fake desktop: window ids with a list of files and a selected index.
    #[derive(Default)]
    struct Fake {
        files: Vec<Item>,
        selected: Option<usize>,
        log: Vec<String>,
        presented: Vec<Preview>,
        following: bool,
        tokens: u32,
        fail_selection: bool,
    }

    impl Platform for Fake {
        type Origin = u32;

        fn selected(&mut self, _: &u32) -> Result<Option<Item>, String> {
            if self.fail_selection {
                return Err("busy".into());
            }
            Ok(self.selected.map(|index| self.files[index].clone()))
        }

        fn select_neighbour(&mut self, _: &u32, forward: bool) -> Result<(), String> {
            let index = self.selected.ok_or("nothing")?;
            let next = if forward {
                index.checked_add(1).filter(|&i| i < self.files.len())
            } else {
                index.checked_sub(1)
            };
            self.selected = Some(next.ok_or("end")?);
            Ok(())
        }

        fn present(&mut self, preview: &Preview) {
            self.presented.push(preview.clone());
            self.log.push("present".into());
        }

        fn show(&mut self, origin: Option<&u32>, content: Option<(u32, u32)>, activate: bool) {
            self.log
                .push(format!("show {origin:?} {content:?} {activate}"));
        }

        fn hide(&mut self, _: Option<&u32>) {
            self.log.push("hide".into());
        }

        fn open(&mut self, path: &Path) -> Result<(), String> {
            let name = path.file_name().unwrap().to_string_lossy();
            self.log.push(format!("open {name}"));
            Ok(())
        }

        fn set_following(&mut self, following: bool) {
            self.following = following;
        }

        fn new_token(&mut self) -> String {
            self.tokens += 1;
            format!("t{}", self.tokens)
        }

        fn warn(&mut self, message: &str) {
            self.log.push(format!("warn {message}"));
        }
    }

    struct Setup {
        controller: Controller<Fake>,
        _dir: TempDir,
        now: Instant,
    }

    /// Three files, the first one selected.
    fn setup() -> Setup {
        let dir = TempDir::new();
        let files = ["a.png", "b.png", "c.exe"]
            .map(|name| {
                let path = dir.0.join(name);
                fs::write(&path, b"\x89PNG\r\n\x1a\n").unwrap();
                Item::Path(path)
            })
            .to_vec();
        let fake = Fake {
            files,
            selected: Some(0),
            ..Fake::default()
        };
        Setup {
            controller: Controller::new(fake),
            _dir: dir,
            now: Instant::now(),
        }
    }

    impl Setup {
        fn send(&mut self, event: Event<u32>) {
            self.controller.handle(event, self.now);
        }

        fn wait(&mut self, time: Duration) {
            self.now += time;
            self.send(Event::Tick);
        }

        fn fake(&mut self) -> &mut Fake {
            &mut self.controller.platform
        }

        fn name(&mut self) -> String {
            match &self.fake().presented.last().unwrap().content {
                Content::Item(description) => description.name.clone(),
                Content::Welcome { .. } => "welcome".into(),
            }
        }

        fn ready(&mut self) {
            let token = self.fake().presented.last().unwrap().token.clone();
            self.send(Event::Ready {
                token,
                size: Some((10, 20)),
            });
        }

        fn log(&mut self) -> Vec<String> {
            std::mem::take(&mut self.fake().log)
        }
    }

    #[test]
    fn space_opens_the_selection_and_shows_it_when_ready_without_taking_focus() {
        let mut s = setup();
        s.send(Event::Toggle(7));
        assert_eq!(s.name(), "a.png");
        assert!(s.fake().presented[0].file.is_some());
        assert!(s.fake().following);
        assert_eq!(s.log(), ["present"]);
        s.ready();
        assert_eq!(s.log(), ["show Some(7) Some((10, 20)) false"]);
    }

    #[test]
    fn second_space_closes() {
        let mut s = setup();
        s.send(Event::Toggle(7));
        s.send(Event::Toggle(7));
        assert_eq!(s.log(), ["present", "hide"]);
        assert!(!s.fake().following);
        assert_eq!(s.controller.next_wake(s.now), None);
    }

    #[test]
    fn nothing_selected_or_a_failure_opens_nothing_and_releases_the_keys() {
        let mut s = setup();
        s.fake().selected = None;
        s.fake().following = true;
        s.send(Event::Toggle(7));
        assert!(!s.fake().following);
        assert!(s.log().is_empty());
        s.fake().fail_selection = true;
        s.send(Event::Toggle(7));
        assert_eq!(s.log(), ["warn busy"]);
    }

    #[test]
    fn window_appears_even_if_the_interface_never_answers() {
        let mut s = setup();
        s.send(Event::Toggle(7));
        s.log();
        s.wait(Duration::from_millis(300));
        assert!(s.log().is_empty());
        s.wait(Duration::from_millis(400));
        assert_eq!(s.log(), ["show Some(7) None false"]);
    }

    #[test]
    fn arrows_move_the_selection_and_the_preview() {
        let mut s = setup();
        s.send(Event::Toggle(7));
        s.send(Event::StepFrom(7, true));
        assert_eq!(s.name(), "b.png");
        s.send(Event::Step(false));
        assert_eq!(s.name(), "a.png");
    }

    #[test]
    fn stepping_past_the_end_changes_nothing() {
        let mut s = setup();
        s.send(Event::Toggle(7));
        s.log();
        s.send(Event::Step(false));
        assert_eq!(s.log(), ["warn end"]);
    }

    #[test]
    fn arrows_do_nothing_while_hidden() {
        let mut s = setup();
        s.send(Event::StepFrom(7, true));
        assert_eq!(s.fake().selected, Some(0));
        assert!(s.log().is_empty());
    }

    #[test]
    fn preview_follows_a_selection_made_with_the_mouse() {
        let mut s = setup();
        s.send(Event::Toggle(7));
        s.ready();
        s.fake().selected = Some(1);
        s.wait(FOLLOW_INTERVAL);
        assert_eq!(s.name(), "b.png");
        let presented = s.fake().presented.len();
        s.wait(FOLLOW_INTERVAL);
        assert_eq!(s.fake().presented.len(), presented, "unchanged selection");
    }

    #[test]
    fn follow_failures_are_quiet_and_keep_the_content() {
        let mut s = setup();
        s.send(Event::Toggle(7));
        s.ready();
        s.log();
        s.fake().fail_selection = true;
        s.wait(FOLLOW_INTERVAL);
        assert!(s.log().is_empty());
    }

    #[test]
    fn a_late_ready_for_old_content_is_ignored() {
        let mut s = setup();
        s.send(Event::Toggle(7));
        s.send(Event::Step(true));
        s.log();
        s.send(Event::Ready {
            token: "t1".into(),
            size: None,
        });
        assert!(s.log().is_empty());
    }

    #[test]
    fn open_runs_the_default_app_and_closes() {
        let mut s = setup();
        s.send(Event::Toggle(7));
        s.log();
        s.send(Event::OpenCurrent);
        assert_eq!(s.log(), ["open a.png", "hide"]);
    }

    #[test]
    fn open_never_runs_a_program() {
        let mut s = setup();
        s.fake().selected = Some(2);
        s.send(Event::Toggle(7));
        s.log();
        s.send(Event::OpenCurrent);
        assert!(s.log().is_empty());
    }

    #[test]
    fn welcome_takes_focus_once_and_leaves_explorer_keys_alone() {
        let mut s = setup();
        s.send(Event::Welcome { problem: None });
        assert!(!s.fake().following);
        s.ready();
        s.ready();
        assert_eq!(
            s.log(),
            [
                "present",
                "show None Some((10, 20)) true",
                "show None Some((10, 20)) false"
            ]
        );
        // No polling for a screen that follows nothing.
        assert_eq!(s.controller.next_wake(s.now), None);
    }

    #[test]
    fn space_in_explorer_replaces_the_welcome_screen_with_the_file() {
        let mut s = setup();
        s.send(Event::Welcome { problem: None });
        s.send(Event::Toggle(7));
        assert_eq!(s.name(), "a.png");
        assert!(s.fake().following);
    }

    #[test]
    fn items_without_a_path_get_a_card() {
        let mut s = setup();
        s.fake().files[0] = Item::Virtual("photo.jpg".into());
        s.send(Event::Toggle(7));
        assert_eq!(s.name(), "photo.jpg");
        assert!(s.fake().presented[0].file.is_none());
    }

    #[test]
    fn tokens_change_with_every_preview() {
        let mut s = setup();
        s.send(Event::Toggle(7));
        s.send(Event::Step(true));
        let tokens: Vec<_> = s.fake().presented.iter().map(|p| p.token.clone()).collect();
        assert_eq!(tokens, ["t1", "t2"]);
    }
}
