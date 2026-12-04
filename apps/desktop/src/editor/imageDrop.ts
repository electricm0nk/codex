// Drag-in images (decisions.md §18, §21 Q-F): an image file dropped on the editor is copied into
// the campaign's `Attachments/` by the caller's `saveAttachment` and linked as `![](Attachments/<name>)`.

/** Saves the bytes under `Attachments/`; resolves to the path it used (a collision adds `-2`). */
export type SaveAttachment = (name: string, bytes: Uint8Array) => Promise<string>;

const IMAGE_EXTENSION = /\.(png|jpe?g|gif|webp|svg|bmp|avif)$/i;

export function isImageFile(file: File): boolean {
  return file.type.startsWith('image/') || IMAGE_EXTENSION.test(file.name);
}

/** MDXEditor's `imageUploadHandler`: saves one dropped or pasted image and resolves to the path it links. */
export function imageUploadHandler(save: SaveAttachment): (file: File) => Promise<string> {
  return async (file) => {
    if (!isImageFile(file)) throw new Error(`${file.name} is not an image`);
    return save(file.name, new Uint8Array(await file.arrayBuffer()));
  };
}
