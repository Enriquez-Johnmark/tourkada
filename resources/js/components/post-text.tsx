import Markdown, { type Components } from 'react-markdown';

const parts: Components = {
    // The page has a title of its own...
    h1: ({ children }) => <h2>{children}</h2>,
};

/**
 * A blog post's text, written in Markdown. HTML in it shows as plain text, and links can't run code. Pictures would
 * load from other websites and tell them who is reading, so they are left out.
 */
export function PostText({ text }: { text: string }) {
    return (
        <div className="post-text">
            <Markdown components={parts} disallowedElements={['img']}>
                {text}
            </Markdown>
        </div>
    );
}
