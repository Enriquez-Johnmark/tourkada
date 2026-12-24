export const toSlug = (title: string) =>
    title
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-|-$/g, '');

/** What someone typed between commas, without repeats. */
export const splitWords = (text: string) => [
    ...new Set(
        text
            .split(',')
            .map((word) => word.trim())
            .filter(Boolean),
    ),
];

/** Move to the first mistake. React may mark it a few frames after the answer arrives, so this looks more than once. */
export function focusFirstError() {
    let frames = 0;
    const look = () => {
        const field = document.querySelector<HTMLElement>('form [aria-invalid="true"]');

        if (field) {
            for (let fold = field.closest('details'); fold; fold = fold.parentElement?.closest('details') ?? null) {
                fold.open = true;
            }

            field.focus();
        } else if (++frames < 30) {
            requestAnimationFrame(look);
        }
    };

    requestAnimationFrame(look);
}
