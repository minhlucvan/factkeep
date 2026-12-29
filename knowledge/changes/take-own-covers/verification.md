# Verification

## Red

The tests were written after the field, so there is no red run of them before it. Each guard was taken out once, and
`cargo test -p factkeep --test server an_image_of_the_space_is_a_cover` run:

```text
a drawing of SVG is a cover: FAILED
an image in the trash is a cover: ok
```

So nothing said that a person cannot choose an image from the trash. The test asks for that now, and fails without the guard.

## Green

## The whole, on 29 December, with frame, page, work and DeepAgent joined (4044c171)

`cargo xtask verify`:

```text
Totals: 63 passed, 0 failed (63 items)
verify passed
```

4,092 tests passed, 0 failed, 964 ignored (a vault, a browser or a measurement). `cargo test -p factkeep --test server` alone:
737 passed.
