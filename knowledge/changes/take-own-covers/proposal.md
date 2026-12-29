# A page takes an own picture as its cover

## Why

A page can have one of the covers that come with Factkeep. The owner wants own pictures too.

## What Changes

- **`cover` of a page can name an image of the space:** `cover: "[[pictures/field]]"`. Other programs show the link.
- `page.look` takes `picture` beside `cover`, and the look of a page tells it.

## Capabilities

### New Capabilities

- `own-covers`: an image of the space as the cover of a page

### Modified Capabilities

None.

## Impact

- **Owner of the change:** `crates/contract/src/face.rs` and `crates/core/src/face.rs`. The image itself goes in as every image does, with the same limits.
