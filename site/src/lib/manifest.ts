import { readFileSync } from 'node:fs';

/** One photo, as written by `studio`. See "Manifest" in SPEC.md. */
export interface Photo {
  hash: string;
  width: number;
  height: number;
  colour: string;
  sizes: number[];
}

export interface Manifest {
  version: 1;
  photos: Record<string, Photo>;
}

export function loadManifest(path: string | URL): Manifest {
  const manifest = JSON.parse(readFileSync(path, 'utf8'));
  if (manifest.version !== 1) {
    throw new Error(`${path}: expected manifest version 1, found ${manifest.version}`);
  }
  return manifest;
}

/** Finds a photo, or fails naming the file that asked for it. */
export function findPhoto(manifest: Manifest, key: string, usedIn: string): Photo {
  const photo = Object.hasOwn(manifest.photos, key) ? manifest.photos[key] : undefined;
  if (!photo) {
    throw new Error(`${usedIn}: photo "${key}" is not in content/manifest.json. Run "studio build".`);
  }
  return photo;
}
