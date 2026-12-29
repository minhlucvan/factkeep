# Design

- `Face` gets `picture`, a key. At most one of `cover` and `picture` is there.
- The page keeps a link in the field `cover`, so a move of the image is followed as for every link.
- Only an image that stands in the same space counts: PNG, JPEG, GIF or WebP by its bytes. SVG can hold programs and is refused.
- The app shows it from `/v1/page/content`, which asks for the login. A picture that is gone or in the trash is no cover, and the page says nothing broken.
- No address outside of the space is taken. Else opening a page would tell another server who reads it.
