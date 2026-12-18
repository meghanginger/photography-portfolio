import { relative, dirname, sep } from 'node:path';
import type { Root, Image, Paragraph, RootContent } from 'mdast';
import type { ContainerDirective } from 'mdast-util-directive';
import type { VFile } from 'vfile';
import { visit, SKIP, type VisitorResult } from 'unist-util-visit';
import { findPhoto, type Manifest } from './manifest.ts';
import { pictureData, type Layout } from './picture.ts';

interface Options {
  contentDir: string;
  imageBase: string;
  getManifest: () => Manifest;
}

const BLOCKS: Record<string, { min: number; max: number; rule: string }> = {
  full: { min: 1, max: 1, rule: 'exactly one photo' },
  pair: { min: 2, max: 2, rule: 'exactly two photos' },
  grid: { min: 3, max: Infinity, rule: 'three or more photos' },
};

/** Builds an HTML element in the form remark-rehype understands. */
function element(tag: string, properties: Record<string, unknown>, children: unknown[] = []) {
  return {
    type: 'photoElement',
    data: { hName: tag, hProperties: properties },
    children,
  } as unknown as RootContent;
}

/** The images in a paragraph, or null if it holds anything else. */
function onlyImages(paragraph: Paragraph): Image[] | null {
  const images: Image[] = [];
  for (const child of paragraph.children) {
    if (child.type === 'image') images.push(child);
    else if (child.type === 'break') continue;
    else if (child.type === 'text' && child.value.trim() === '') continue;
    else return null;
  }
  return images.length > 0 ? images : null;
}

/** Turns Markdown images and :::full, :::pair and :::grid blocks into figures. */
export function remarkPhotos({ contentDir, imageBase, getManifest }: Options) {
  return (tree: Root, file: VFile) => {
    const path = file.path;
    const name = `content/${relative(contentDir, path).split(sep).join('/')}`;
    const folder = relative(contentDir, dirname(path)).split(sep).join('/');
    const at = (node: { position?: Root['position'] }) =>
      node.position ? `${name}:${node.position.start.line}` : name;

    const figure = (image: Image, layout: Layout) => {
      if (!image.alt?.trim()) throw new Error(`${at(image)}: photo "${image.url}" has no alt text.`);
      const key = [folder, decodeURI(image.url)].filter(Boolean).join('/');
      const photo = findPhoto(getManifest(), key, at(image));
      const data = pictureData(photo, layout, imageBase);
      const picture = element('picture', {}, [
        element('source', { type: 'image/avif', srcSet: data.avif, sizes: data.sizes }),
        element('img', {
          src: data.src,
          srcSet: data.jpg,
          sizes: data.sizes,
          width: data.width,
          height: data.height,
          alt: image.alt,
          loading: 'lazy',
          decoding: 'async',
          style: `background-color: ${data.colour}`,
        }),
      ]);
      const caption = image.title
        ? [element('figcaption', {}, [{ type: 'text', value: image.title }])]
        : [];
      return element('figure', { className: ['photo', layout], style: `--ratio: ${data.ratio}` }, [
        picture,
        ...caption,
      ]);
    };

    visit(tree, (node, index, parent): VisitorResult => {
      if (node.type === 'containerDirective') {
        const block = node as ContainerDirective;
        const rule = BLOCKS[block.name];
        if (!rule) {
          throw new Error(`${at(block)}: unknown block ":::${block.name}". Use full, pair or grid.`);
        }
        const images = block.children.flatMap((child) => {
          const found = child.type === 'paragraph' ? onlyImages(child) : null;
          if (!found) throw new Error(`${at(child)}: ":::${block.name}" may only contain photos.`);
          return found;
        });
        if (images.length < rule.min || images.length > rule.max) {
          throw new Error(
            `${at(block)}: ":::${block.name}" needs ${rule.rule}, found ${images.length}.`,
          );
        }
        const layout = block.name as Layout;
        const figures = images.map((image) => figure(image, layout));
        const replacement =
          layout === 'full' ? figures[0]! : element('div', { className: ['photos', layout] }, figures);
        parent!.children.splice(index!, 1, replacement as never);
        return [SKIP, index! + 1];
      }

      if (node.type === 'textDirective' || node.type === 'leafDirective') {
        // Ordinary prose such as "at 5:30" can look like a directive. Put it back as typed.
        const { start, end } = node.position!;
        const original = String(file.value).slice(start.offset, end.offset);
        parent!.children.splice(index!, 1, { type: 'text', value: original } as never);
        return [SKIP, index! + 1];
      }

      if (node.type === 'paragraph') {
        const images = onlyImages(node);
        if (images) {
          const figures = images.map((image) => figure(image, 'column'));
          parent!.children.splice(index!, 1, ...(figures as never[]));
          return [SKIP, index! + figures.length];
        }
      }

      if (node.type === 'image') {
        throw new Error(`${at(node)}: put the photo "${node.url}" on its own line, with a blank line around it.`);
      }
      if (node.type === 'imageReference') {
        throw new Error(`${at(node)}: write photos as ![alt text](file.jpg).`);
      }
      return undefined;
    });
  };
}
