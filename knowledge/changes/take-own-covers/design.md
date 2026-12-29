# Design

- `Face` gets `picture`, a key. At most one of `cover` and `picture` is there.
- The page keeps a link in the field `cover`, so a move of the image is followed as for every link.
- Only an image that stands in the same space counts: PNG, JPEG, GIF or WebP by the type in its record, as everywhere else. The app draws it as an image, which runs nothing. SVG can hold programs and is refused.
- The core says only what the page itself says. Where the link leads, and whether an image stands there that this person may see, the server says when someone opens the page. Until then the field stays a property like all others, so nothing hides in it.
- Lists and tables do not tell an own picture yet. There `cover` is a link like any other.
- The app shows it from `/v1/page/content`, which asks for the login. A picture that is gone or in the trash is no cover, and the page says nothing broken.
- No address outside of the space is taken. Else opening a page would tell another server who reads it.
