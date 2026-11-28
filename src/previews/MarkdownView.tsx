import Markdown from "react-markdown";
import remarkGfm from "remark-gfm";

/**
 * Renders Markdown. HTML inside the file is not interpreted, links do not
 * navigate and nothing is loaded from elsewhere.
 */
export default function MarkdownView({ text }: { text: string }) {
  return (
    <article className="markdown selectable">
      <Markdown
        remarkPlugins={[remarkGfm]}
        components={{
          a: ({ children, href }) => (
            <span className="link" title={href}>
              {children}
            </span>
          ),
          img: ({ alt }) => <span className="picture">🖼 {alt || "picture"}</span>,
        }}
      >
        {text}
      </Markdown>
    </article>
  );
}
