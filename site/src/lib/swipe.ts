/** How far a finger must travel, in CSS pixels, to count as a swipe. */
export const SWIPE_DISTANCE = 50;

/**
 * Which way a drag moves through the photos: 1 for the next photo (dragging
 * left), -1 for the previous one (dragging right), 0 for a tap or a mostly
 * vertical drag.
 */
export function swipeStep(dx: number, dy: number): -1 | 0 | 1 {
  if (Math.abs(dx) < SWIPE_DISTANCE || Math.abs(dx) <= Math.abs(dy)) return 0;
  return dx < 0 ? 1 : -1;
}
