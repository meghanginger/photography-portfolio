import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { parse } from 'yaml';
import { findPhoto, type Manifest } from './manifest.ts';
import { pictureData } from './picture.ts';

const NAME = 'content/portfolio/portfolio.yaml';

/**
 * Reads the portfolio in the order written. The format is described at the top
 * of portfolio.yaml. Fails, naming the file and the photo, when a photo is not
 * in the manifest or has no alt text.
 */
export function loadPortfolio(contentDir: string, manifest: Manifest, imageBase: string) {
  let list: unknown;
  try {
    list = parse(readFileSync(resolve(contentDir, 'portfolio/portfolio.yaml'), 'utf8'));
  } catch (error) {
    throw new Error(`${NAME}: ${(error as Error).message}`);
  }
  if (!Array.isArray(list)) {
    throw new Error(`${NAME}: expected a list of photos, each starting with "- file:".`);
  }

  return list.map((entry: unknown, index) => {
    const at = `${NAME}: photo ${index + 1}`;
    if (typeof entry !== 'object' || entry === null || Array.isArray(entry)) {
      throw new Error(`${at} should have file, alt and an optional caption.`);
    }
    const { file, alt, caption, ...unknown } = entry as Record<string, unknown>;
    const extra = Object.keys(unknown);
    if (extra.length > 0) throw new Error(`${at}: unknown field "${extra[0]}". Use file, alt and caption.`);
    if (typeof file !== 'string' || !file.trim()) throw new Error(`${at} has no file name.`);
    const label = `${at} ("${file}")`;
    if (typeof alt !== 'string' || !alt.trim()) throw new Error(`${label} has no alt text.`);
    if (caption !== undefined && caption !== null && typeof caption !== 'string') {
      throw new Error(`${label}: caption should be text.`);
    }
    const photo = findPhoto(manifest, `portfolio/${file.trim()}`, label);
    return {
      alt: alt.trim(),
      caption: caption?.trim() || undefined,
      picture: pictureData(photo, 'portfolio', imageBase),
      full: pictureData(photo, 'viewer', imageBase),
    };
  });
}
