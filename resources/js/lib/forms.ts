export const toSlug = (title: string) =>
    title
        .normalize('NFD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-|-$/g, '');

/** Move to the first mistake. React may mark it a few frames after the answer arrives, so this looks more than once. */
export function focusFirstError() {
    let frames = 0;
    const look = () => {
        const field = document.querySelector<HTMLElement>('form [aria-invalid="true"]');

        if (field) {
            field.focus();
        } else if (++frames < 30) {
            requestAnimationFrame(look);
        }
    };

    requestAnimationFrame(look);
}
