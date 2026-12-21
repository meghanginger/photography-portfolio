import { expect, test } from 'vitest';
import { SWIPE_DISTANCE, swipeStep } from '../../src/lib/swipe.ts';

test('dragging left shows the next photo, dragging right the previous one', () => {
  expect(swipeStep(-120, 10)).toBe(1);
  expect(swipeStep(120, -10)).toBe(-1);
});

test('taps, short drags and scrolling up or down do not change photo', () => {
  expect(swipeStep(0, 0)).toBe(0);
  expect(swipeStep(SWIPE_DISTANCE - 1, 0)).toBe(0);
  expect(swipeStep(-80, 200)).toBe(0);
});
