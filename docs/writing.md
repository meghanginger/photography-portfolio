# Writing essays and pages

How to place photos in an essay or on the about page. For the full publishing steps, see `crates/studio/README.md`.

## Where things go

| Page | Text | Photos |
|---|---|---|
| An essay | `content/posts/<slug>/index.md` | Beside it, in `content/posts/<slug>/` |
| About | `content/about/index.md` | Beside it, in `content/about/` |
| Portfolio | `content/portfolio/portfolio.yaml` | Beside it, in `content/portfolio/` |

Refer to a photo by its file name, such as `01.jpg`. It must be in the same folder as the text. After adding or changing a photo, run `studio build`.

## The four layouts

### In the text column (the default)

```markdown
![Frost on a field gate at dawn](01.jpg "Optional caption")
```

- On its own line, with a blank line above and below.
- As wide as the text, up to 680 px.
- A tall photo is limited to 88% of the window's height. It gets narrower and stays centred.

### `:::full`: wide, exactly one photo

```markdown
:::full
![The estuary at low tide](02.jpg)
:::
```

- Up to 1200 px wide.
- Its height is limited to 92% of the window.

### `:::pair`: side by side, exactly two photos

```markdown
:::pair
![A doorway](03.jpg)
![The same doorway at night](04.jpg "Each photo has its own caption")
:::
```

- Together up to 1200 px wide, with a 20 px gap.
- Widths follow each photo's shape, so both are the same height, even a portrait beside a landscape.
- They stack on screens narrower than 640 px.

### `:::grid`: three or more photos

```markdown
:::grid
![A chair by the window](05.jpg)
![The same chair in shadow](06.jpg)
![The empty room](07.jpg)
:::
```

- Rows up to 1200 px wide, wrapping onto new rows as needed.
- Widths follow each photo's shape, so a row's photos are about the same height.
- They stack on phones.

## Rules for every layout

- **Never cropped,** in any layout or on the Collections page.
- **Alt text is required.** The words in `![…]` describe the photo for people who cannot see it.
- **Captions are optional.** Add text in quotes after the file name. It appears small and grey under the photo.
- **The same photo can be used more than once,** but only from its own folder.
- **Photos load as you scroll,** showing their average colour until they arrive.

The build stops, naming the file and line, when:

- a photo shares a paragraph with text
- a block holds anything but photos
- a block has the wrong number of photos
- a block name is misspelt
- a photo has not been through `studio build`

## Essays only

- `cover: 01.jpg` in the header sets the photo shown for it on the Collections page, shown at text-column width. It does not have to appear in the essay itself.
- `draft: true` shows the essay in `npm run dev` only. `studio publish` neither uploads its photos nor commits it.

The about page has no draft setting: whatever is in `content/about/` goes out with the next `studio publish`.

## The portfolio

- `content/portfolio/portfolio.yaml` lists the photos. Its top explains each field. A photo shows only once it is in this list and `studio build` has run.
- The portfolio is the home page: a mosaic of whole photos: 1 column on phones, 2 on tablets, 3 on wider screens. The columns fill top to bottom, so in the list the first photos run down the left column, then the next column, and so on.
- Captions show only when a photo is opened full screen, not in the mosaic.
- Clicking a photo shows it full screen over the page. Arrow keys, swiping and the Previous and Next buttons move through the list in order; Escape, Close or a click beside the photo closes it.
