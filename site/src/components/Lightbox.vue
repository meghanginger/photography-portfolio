<script setup lang="ts">
/**
 * Shows a portfolio photo full screen, over the page, when it is clicked.
 *
 * The page is plain HTML: each photo is a link to its largest JPEG, so it
 * still works before this loads or without JavaScript. Once loaded, this
 * catches clicks on links marked `data-viewer="<index>"` and opens a modal
 * <dialog>, which keeps keyboard focus inside and closes on Escape.
 */
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue';
import type { pictureData } from '../lib/picture.ts';
import { swipeStep } from '../lib/swipe.ts';

export interface ViewerPhoto {
  alt: string;
  caption?: string | undefined;
  full: ReturnType<typeof pictureData>;
}

const props = defineProps<{ photos: ViewerPhoto[] }>();

const dialog = ref<HTMLDialogElement>();
const index = ref<number | null>(null);
const photo = computed(() => (index.value === null ? undefined : props.photos[index.value]));

function linkFor(i: number) {
  return document.querySelector<HTMLAnchorElement>(`a[data-viewer="${i}"]`);
}

/** Starts the next and previous photos downloading, so moving on is instant. */
function preloadAround(i: number) {
  for (const n of [i + 1, i - 1]) {
    const next = props.photos[(n + props.photos.length) % props.photos.length];
    if (!next) continue;
    const image = new Image();
    image.sizes = next.full.sizes;
    image.srcset = next.full.avif;
  }
}

/**
 * Opened from the keyboard, focus goes to the first button, as usual for a
 * dialog. Opened by a tap or click, focus stays on the dialog itself, so
 * phones, which show focus rings after a tap, draw no box around Close.
 */
async function open(i: number, byKeyboard: boolean) {
  index.value = i;
  // Wait for the buttons to exist, so the dialog can move focus to them.
  await nextTick();
  dialog.value?.showModal();
  if (!byKeyboard) dialog.value?.focus();
  preloadAround(i);
}

function step(by: number) {
  if (index.value === null || by === 0) return;
  index.value = (index.value + by + props.photos.length) % props.photos.length;
  preloadAround(index.value);
}

function close() {
  dialog.value?.close();
}

/** Runs however the dialog closed: Escape, a button or a click outside. */
function closed() {
  const last = index.value;
  index.value = null;
  // Back to the photo last shown, which scrolls the page to it if needed.
  if (last !== null) linkFor(last)?.focus();
}

function onKey(event: KeyboardEvent) {
  if (event.key === 'ArrowRight') step(1);
  else if (event.key === 'ArrowLeft') step(-1);
  else return;
  event.preventDefault();
}

// Swipe: compare where a press starts and ends.
let start: { x: number; y: number; onEmpty: boolean } | null = null;
let tapOnEmpty = false;

/** The space around the photo, as opposed to the photo, caption or buttons. */
function isEmpty(target: EventTarget | null) {
  return target === dialog.value || (target as Element | null)?.classList?.contains('stage') === true;
}

function onPointerDown(event: PointerEvent) {
  start = { x: event.clientX, y: event.clientY, onEmpty: isEmpty(event.target) };
  tapOnEmpty = false;
}

function onPointerUp(event: PointerEvent) {
  if (!start) return;
  const dx = event.clientX - start.x;
  const dy = event.clientY - start.y;
  tapOnEmpty = start.onEmpty && isEmpty(event.target) && Math.hypot(dx, dy) < 10;
  start = null;
  step(swipeStep(dx, dy));
}

/** A tap on the empty space around the photo closes it; a swipe never does. */
function onClick(event: MouseEvent) {
  // A click with no press before it comes from the keyboard, not a pointer.
  if (tapOnEmpty && isEmpty(event.target)) close();
  tapOnEmpty = false;
}

function onPageClick(event: MouseEvent) {
  // Let people open the photo in a new tab with a modified click.
  if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
  const link = (event.target as Element).closest<HTMLAnchorElement>('a[data-viewer]');
  if (!link) return;
  event.preventDefault();
  // A click made with Enter has no click count.
  open(Number(link.dataset.viewer), event.detail === 0);
}

onMounted(() => document.addEventListener('click', onPageClick));
onBeforeUnmount(() => document.removeEventListener('click', onPageClick));
</script>

<template>
  <dialog
    ref="dialog"
    class="viewer"
    tabindex="-1"
    aria-label="Photo viewer"
    @close="closed"
    @keydown="onKey"
    @pointerdown="onPointerDown"
    @pointerup="onPointerUp"
    @click="onClick"
  >
    <template v-if="photo && index !== null">
      <div class="bar">
        <p class="count" aria-live="polite">{{ index + 1 }} of {{ photos.length }}</p>
        <button type="button" class="close" @click="close">Close</button>
      </div>
      <figure class="stage">
        <picture :key="photo.full.src">
          <source type="image/avif" :srcset="photo.full.avif" :sizes="photo.full.sizes" />
          <img
            :src="photo.full.src"
            :srcset="photo.full.jpg"
            :sizes="photo.full.sizes"
            :width="photo.full.width"
            :height="photo.full.height"
            :alt="photo.alt"
            :style="{ backgroundColor: photo.full.colour }"
            draggable="false"
          />
        </picture>
        <figcaption v-if="photo.caption">{{ photo.caption }}</figcaption>
      </figure>
      <div class="bar">
        <button type="button" @click="step(-1)">Previous</button>
        <button type="button" @click="step(1)">Next</button>
      </div>
    </template>
  </dialog>
</template>
