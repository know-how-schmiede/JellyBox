//! One bounded snapshot during a seek; normal video remains on the hardware plane.
use gstreamer as gst;
use gstreamer_video::{
    VideoConverter, VideoConverterConfig, VideoCropMeta, VideoFormat, VideoFrameRef, VideoInfo,
};

pub struct StillFrame {
    pub pixels: Vec<u8>,
    pub size: (u32, u32),
    pub stride: usize,
}

fn fit(size: (u32, u32), par: (i32, i32), target: (u32, u32)) -> (i32, i32, i32, i32) {
    let aspect = size.0 as f64 * par.0.max(1) as f64 / (size.1 as f64 * par.1.max(1) as f64);
    let width = (target.1 as f64 * aspect)
        .round()
        .clamp(1.0, target.0 as f64) as i32;
    let height = (width as f64 / aspect).round().clamp(1.0, target.1 as f64) as i32;
    (
        (target.0 as i32 - width) / 2,
        (target.1 as i32 - height) / 2,
        width,
        height,
    )
}

pub fn capture(sample: &gst::Sample, size: (u32, u32)) -> Result<StillFrame, String> {
    if size.0 == 0 || size.1 == 0 || size.0 > 1920 || size.1 > 1080 {
        return Err("Ungültige Standbildgröße".into());
    }
    let buffer = sample.buffer().ok_or("Kein Videobild verfügbar")?;
    let mut caps = sample.caps().ok_or("Videobild ohne Format")?.to_owned();
    let structure = caps.structure(0).ok_or("Videobild ohne Format")?;
    if structure.get::<&str>("format") == Ok("DMA_DRM") {
        let format = match structure.get::<&str>("drm-format") {
            Ok("YU12") => "I420",
            Ok("NV12") => "NV12",
            _ => return Err("Standbildformat nicht unterstützt".into()),
        };
        let writable = caps.make_mut();
        writable
            .structure_mut(0)
            .ok_or("Videobild ohne Format")?
            .set("format", format);
        writable.set_features(0, Some(gst::CapsFeatures::new_empty()));
    }
    let info = VideoInfo::from_caps(&caps).map_err(|e| e.to_string())?;
    if info.width() > 4096 || info.height() > 4096 {
        return Err("Videobild zu groß".into());
    }
    let input =
        VideoFrameRef::from_buffer_ref_readable(buffer, &info).map_err(|e| e.to_string())?;
    let out_info = VideoInfo::builder(VideoFormat::Bgra, size.0, size.1)
        .fps(info.fps())
        .interlace_mode(info.interlace_mode())
        .build()
        .map_err(|e| e.to_string())?;
    let crop = buffer.meta::<VideoCropMeta>().map(|v| v.rect()).unwrap_or((
        0,
        0,
        info.width(),
        info.height(),
    ));
    if crop.2 == 0
        || crop.3 == 0
        || crop.0.saturating_add(crop.2) > info.width()
        || crop.1.saturating_add(crop.3) > info.height()
    {
        return Err("Ungültiger Videobildausschnitt".into());
    }
    let rect = fit(
        (crop.2, crop.3),
        (info.par().numer(), info.par().denom()),
        size,
    );
    let mut config = VideoConverterConfig::new();
    config.set_src_x(crop.0 as i32);
    config.set_src_y(crop.1 as i32);
    config.set_src_width(Some(crop.2 as i32));
    config.set_src_height(Some(crop.3 as i32));
    config.set_dest_x(rect.0);
    config.set_dest_y(rect.1);
    config.set_dest_width(Some(rect.2));
    config.set_dest_height(Some(rect.3));
    let converter =
        VideoConverter::new(&info, &out_info, Some(config)).map_err(|e| e.to_string())?;
    let mut output = gst::Buffer::with_size(out_info.size()).map_err(|e| e.to_string())?;
    {
        let mut frame = VideoFrameRef::from_buffer_ref_writable(
            output.get_mut().ok_or("Standbild nicht beschreibbar")?,
            &out_info,
        )
        .map_err(|e| e.to_string())?;
        converter.frame_ref(&input, &mut frame);
    }
    let pixels = output
        .map_readable()
        .map_err(|e| e.to_string())?
        .as_slice()
        .to_vec();
    Ok(StillFrame {
        pixels,
        size,
        stride: out_info.stride()[0] as usize,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshot_keeps_anamorphic_and_portrait_aspect_inside_the_display() {
        assert_eq!(
            fit((720, 576), (16, 15), (1920, 1080)),
            (240, 0, 1440, 1080)
        );
        assert_eq!(fit((1080, 1920), (1, 1), (1920, 1080)), (656, 0, 608, 1080));
    }
    #[test]
    fn one_raw_frame_is_converted_without_a_decoder_or_display() {
        gst::init().unwrap();
        let info = VideoInfo::builder(VideoFormat::Rgba, 4, 2).build().unwrap();
        let buffer = gst::Buffer::from_mut_slice(vec![255u8; info.size()]);
        let sample = gst::Sample::builder()
            .buffer(&buffer)
            .caps(&info.to_caps().unwrap())
            .build();
        let frame = capture(&sample, (8, 8)).unwrap();
        assert_eq!(frame.pixels.len(), 8 * 8 * 4);
        assert!(frame.pixels.iter().any(|&v| v == 255));
        assert_eq!(&frame.pixels[..3], &[0, 0, 0]);
        let middle = 4 * frame.stride + 4 * 4;
        assert_eq!(&frame.pixels[middle..middle + 3], &[255, 255, 255]);
    }
}
