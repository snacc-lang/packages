# image

Pictures in memory, and PNG, JPEG, GIF, QOI, BMP and PPM for snacc.

```sh
snacc package add https://github.com/snacc-lang/packages --dir image
```

A picture is one plain type: its sides, and its rows in one list. The pixel is a type parameter, and reading a file gives the pixel that you ask for.

```
use image

// A small copy of any picture, as a JPEG.
thumbnail := (file: &List(u8)) -> Result(List(u8)) {
    pic: image.Picture(image.Rgb(u8)) = image.parse(file)?
    small := pic.resized(160, 160 * pic.height / pic.width)
    Ok(image.print(&small, .Jpeg((quality = 85)))?)
}
```

## Reading and writing

| | |
|---|---|
| `parse(&bytes, limits = image.Limits())` | `Result(image.Picture(P), image.Error)`, of any of the formats |
| `print(&picture, as)` | `Result(List(u8), image.Error)`, with `as` one of `.Png()`, `.Jpeg()`, `.Gif`, `.Qoi`, `.Bmp`, `.Pnm` |
| `parse_frames(&bytes)`, `animation.print()` | every frame of a GIF, each as it is seen |
| `info(&bytes)` | sides, layout and what else the file says, without the pixels |
| `kind(&bytes)` | the format, by the first bytes |

The pixels are `Gray(T)`, `GrayAlpha(T)`, `Rgb(T)` and `Rgba(T)` with `T` being `u8` or `u16`, and any type of yours that fits `image.Pixel`. `info(..).layout` says which one loses nothing. `info` refuses a file that claims a side below 1. Asking for another converts, as `converted()` does.

Writing never drops or rounds anything. A picture that a format cannot hold is an error that says what to do: 16 bits in a JPEG, half transparency in a GIF, more than 256 colors in a palette.

| Format | Reads | Writes |
|---|---|---|
| PNG | every color type and depth, interlaced, `gAMA`, `sRGB`, `tRNS`, text, `eXIf` | the same |
| JPEG | baseline, extended and progressive, 8 bits, gray and color | baseline, quality 1 to 100, `.Full`, `.Half` or `.Quarter` color |
| GIF | all frames, delays, loops, comments | the same, at most 256 colors in a frame |
| QOI | all | RGB and RGBA |
| BMP | 1 to 32 bits, masks, RLE4 and RLE8 | 8-bit gray, 24 and 32 bits |
| PPM, PGM | `P2`, `P3`, `P5`, `P6`, up to 16 bits | `P5`, `P6` |

**Not here:** WebP and AVIF. Neither are color profiles (`iCCP` is passed over), the animation of APNG (you get its still picture), CMYK, arithmetic coded, lossless or 12-bit JPEG.

PNG options are `interlaced`, `form` to store the pixels another way (such as `image.PngForm(.Indexed, 4)`), `meta` and `tries`. JPEG options are `quality`, `chroma` and `meta`. JPEG keeps `exif` and texts called `Comment`.

`info` gives the comments of a GIF too, and reads the whole file for them, so a cut GIF is an error. Reading a picture or an animation leaves them out: ask `info`, and hand them to `print` to keep them. A text of `meta` is always UTF-8. A comment of JPEG or GIF that is not is read as Latin-1, a PNG whose `iTXt` is not is refused, and so is writing a text that is not.

## Working on pictures

| | |
|---|---|
| `Picture.filled(width, height, pixel)`, `get(x, y)`, `set(x, y, pixel)` | |
| `cropped(x, y, width, height)`, `flipped(axis)`, `turned(quarters)` | new pictures |
| `oriented(n)` | upright, as `meta.orientation()` of a photo says |
| `resized(width, height, filter = .Lanczos, curve = .Srgb)` | `.Nearest`, `.Box`, `.Triangle`, `.CatmullRom`, `.Mitchell`, `.Lanczos` |
| `draw(&top, x, y, mode = .Over, opacity = 1, curve = .Srgb)` | `.Over`, `.Add`, `.Multiply`, `.Screen` |
| `converted()` | the pixel type that is expected |
| `quantized(most = 256)` | at most so many colors, by median cut, without dithering |

Resizing and drawing work in linear light, so half black and half white is 188 and not 128. Give `.Linear` for samples that are not sRGB, such as heights or masks. Gray from color weighs red, green and blue as JPEG does.

`pic.resized(800, 600, cores = 8)` shares the work among 8 threads and gives the same picture. Without it everything here stays on one core.

Nothing is applied without being asked: gamma and the Exif orientation are reported, and the samples are those of the file.

## Files that you do not trust

Every file is treated as one. A size that lies, a bomb, a broken table or a file that is cut short is an `image.Error` with the byte where it showed: `PNG: byte 8: 4294967295 pixels are more than the limit of ..`.

`image.Limits(pixels = 100_000_000, bytes = 1024 * 1024 * 1024, scans = 100)` is what a file may ask for. `bytes` counts what reading takes, all frames of an animation together. The picture you get is `pixels` times the size of your pixel. `scans` is for progressive JPEG, where each one costs time for the whole picture. Lower them for files from strangers.

It is stricter than most viewers. A wrong check sum, a missing end marker or stray bytes in JPEG data are errors and not warnings.

## Every name, in one test

```test
use image

test "image" {
    mut pic: image.Picture(image.Rgba(u8)) = image.Picture.filled(4, 2, image.Rgba(200, 10, 10, 255))
    pic.set(0, 0, image.Rgba(0, 0, 0, 255))
    pic.get(0, 0) == Some(image.Rgba(0, 0, 0, 255))
    bytes := image.print(&pic, .Png((interlaced = True, form = Some(image.PngForm(.Indexed, 1)))))?
    image.kind(&bytes) is Some(Png)
    about := image.info(&bytes)?
    about.layout == image.Layout(True, False, 8)
    about.meta.orientation() == None
    again: image.Picture(image.Rgba(u8)) = image.parse(&bytes, image.Limits(pixels = 8))?
    again == pic
    pic.cropped(1, 0, 3, 2).turned(1).flipped(.Vertical).oriented(3).height == 3
    pic.draw(&again, x = 2, mode = .Screen, opacity = 0.5)
    gray: image.Picture(image.Gray(u8)) = pic.resized(2, 1, .Mitchell).converted()
    gray.width == 2
    pic.quantized(2).width == 4
    animation := image.Animation([image.Frame(pic.quantized(16), 40_000_000)], Some(0))
    gif := animation.print()?
    frames: image.Animation(image.Rgba(u8)) = image.parse_frames(&gif)?
    frames.loops == Some(0) and frames.frames[0].delay == 40_000_000
    cut: Result(image.Picture(image.Rgb(u8)), image.Error) = image.parse(&[0xFF, 0xD8, 0xFF])
    cut is Err(error) and error.at == 3
}
```

## How it is checked

On random pictures, against libpng, libjpeg-turbo and Pillow: PNG is exact in both directions, JPEG reading gives the samples of `djpeg`, and JPEG writing gives the bytes of `cjpeg` for the same settings. The 176 files of [PngSuite](tests/pngsuite) come out as libpng reads them.

The JPEG transforms, upsampling and color conversion follow libjpeg: this software is based in part on the work of the Independent JPEG Group.

`snacc test` runs the tests here, and `snacc test tests/hostile.sn --fuzz 10m` searches for a file that panics. It uses nothing but `std`, and no `raw`.
