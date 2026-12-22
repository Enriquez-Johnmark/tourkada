import type { PackagePhoto } from '@/types';

/** What the server can read. An iPhone turns its own format into JPEG when it sees this list. */
export const pictureTypes = 'image/jpeg,image/png,image/webp';

/** The copies that src/pictures.rs keeps of each photo. */
const widths = [480, 960];

/** Lets the browser choose the smallest copy that is sharp enough. */
export function photoSources({ name, width, height }: PackagePhoto) {
    const copies = [...widths.filter((copy) => copy < width), width];

    return {
        src: `/pictures/${name}-${copies[0]}.jpg`,
        srcSet: copies.map((copy) => `/pictures/${name}-${copy}.jpg ${copy}w`).join(', '),
        width,
        height,
    };
}
