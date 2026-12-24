/** Where guests find something, as a link. */
export function PageLink({ url }: { url: string }) {
    return (
        <p className="text-sm">
            Its page is{' '}
            <a href={url} className="wrap-break-word underline underline-offset-4">
                {url}
            </a>
        </p>
    );
}
