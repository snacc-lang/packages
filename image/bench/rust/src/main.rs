//! The work of `../../main.sn`.

use fast_image_resize::{FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer, images::Image};
use std::hint::black_box;
use std::io::Cursor;
use zune_core::bytestream::ZCursor;

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;

fn png_parse(src: &[u8]) -> i64 {
    let mut decoder = png::Decoder::new(Cursor::new(src));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().expect("a PNG");
    let mut out = vec![0; reader.output_buffer_size().expect("a size")];
    let frame = reader.next_frame(&mut out).expect("a PNG");
    i64::from(frame.width) * i64::from(frame.height)
}

fn png_print(raw: &[u8]) -> i64 {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, WIDTH, HEIGHT);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().expect("a header");
    writer.write_image_data(raw).expect("it prints");
    writer.finish().expect("it ends");
    i64::from(!black_box(out).is_empty())
}

fn jpeg_parse(src: &[u8]) -> i64 {
    let mut decoder = zune_jpeg::JpegDecoder::new(ZCursor::new(src));
    let out = decoder.decode().expect("a JPEG");
    black_box(out).len() as i64 / 3
}

fn jpeg_print(raw: &[u8]) -> i64 {
    let mut out = Vec::new();
    let mut encoder = jpeg_encoder::Encoder::new(&mut out, 75);
    encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::F_2_2);
    encoder
        .encode(raw, WIDTH as u16, HEIGHT as u16, jpeg_encoder::ColorType::Rgb)
        .expect("it prints");
    i64::from(!black_box(out).is_empty())
}

fn gif_parse(src: &[u8]) -> i64 {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    let mut reader = options.read_info(src).expect("a GIF");
    let frame = reader.read_next_frame().expect("a GIF").expect("a frame");
    black_box(&frame.buffer).len() as i64 / 4
}

fn gif_print(indices: &[u8], palette: &[u8]) -> i64 {
    let mut out = Vec::new();
    {
        let mut encoder =
            gif::Encoder::new(&mut out, WIDTH as u16, HEIGHT as u16, palette).expect("a header");
        let frame = gif::Frame {
            width: WIDTH as u16,
            height: HEIGHT as u16,
            buffer: indices.into(),
            ..gif::Frame::default()
        };
        encoder.write_frame(&frame).expect("it prints");
    }
    i64::from(!black_box(out).is_empty())
}

fn resize(raw: &[u8], width: u32, height: u32) -> i64 {
    let src = Image::from_vec_u8(WIDTH, HEIGHT, raw.to_vec(), PixelType::U8x3).expect("pixels");
    let mut out = Image::new(width, height, PixelType::U8x3);
    let options = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3));
    Resizer::new().resize(&src, &mut out, &options).expect("it resizes");
    black_box(out.buffer()).len() as i64 / 3
}

fn main() {
    let mut bench = peer::Bench::from_args();
    let raw = bench.bytes("photo.rgb");
    let flat = bench.bytes("screen.rgb");
    let png = bench.bytes("photo.png");
    let flat_png = bench.bytes("screen.png");
    let jpg = bench.bytes("photo.jpg");
    let qoi = bench.bytes("photo.qoi");
    let gif = bench.bytes("photo.gif");
    bench.case("png.parse.photo", "png", || png_parse(&png));
    bench.case("png.parse.screen", "png", || png_parse(&flat_png));
    bench.case("jpeg.parse", "zune-jpeg", || jpeg_parse(&jpg));
    bench.case("qoi.parse", "qoi", || {
        let (header, out) = qoi::decode_to_vec(&qoi).expect("a QOI");
        black_box(out);
        i64::from(header.width) * i64::from(header.height)
    });
    bench.case("gif.parse", "gif", || gif_parse(&gif));
    bench.case("png.print.photo", "png", || png_print(&raw));
    bench.case("png.print.screen", "png", || png_print(&flat));
    bench.case("jpeg.print", "jpeg-encoder", || jpeg_print(&raw));
    bench.case("qoi.print", "qoi", || {
        qoi::encode_to_vec(&raw, WIDTH, HEIGHT).expect("it prints").len() as i64
    });
    // The palette and indices of the same picture.
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::Indexed);
    let mut reader = options.read_info(&gif[..]).expect("a GIF");
    let global = reader.global_palette().map(<[u8]>::to_vec);
    let frame = reader.read_next_frame().expect("a GIF").expect("a frame");
    let palette = frame.palette.clone().or(global).expect("a palette");
    let indices = frame.buffer.to_vec();
    bench.case("gif.print", "gif", || gif_print(&indices, &palette));
    bench.case("resize.half", "fast_image_resize", || resize(&raw, 512, 384));
    bench.case("resize.thumb", "fast_image_resize", || resize(&raw, 128, 96));
    bench.print();
}
