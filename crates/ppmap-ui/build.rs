use std::env;
use std::fs;
use std::path::PathBuf;

/// Procedurally render a rounded-square planet-map icon (BGRA bottom-up BMP inside ICO)
/// so no external .ico or .png asset needs to be bundled in the repository.
fn render_icon_rgba(size: usize) -> Vec<u8> {
    let mut pixels = vec![0u8; size * size * 4];
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    let radius = s * 0.46;
    let corner = s * 0.22;

    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;

            // Signed distance to rounded square background
            let dx = (px - cx).abs() - (radius - corner);
            let dy = (py - cy).abs() - (radius - corner);
            let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - corner;
            let bg_alpha = (0.5 - outside).clamp(0.0, 1.0);
            if bg_alpha <= 0.0 {
                continue;
            }

            // SEED brand orange gradient (#ff7e29 -> #e65200)
            let t = (py / s).clamp(0.0, 1.0);
            let mut r = 255.0 * (1.0 - t) + 225.0 * t;
            let mut g = 132.0 * (1.0 - t) + 77.0 * t;
            let mut b = 46.0 * (1.0 - t) + 0.0 * t;

            // Stylized tilted ring (ellipse arc)
            let rx = (px - cx) / s;
            let ry = (py - cy) / s;
            let angle = -0.45f32;
            let ex = rx * angle.cos() - ry * angle.sin();
            let ey = rx * angle.sin() + ry * angle.cos();
            let ring_dist = ((ex / 0.36).powi(2) + (ey / 0.12).powi(2)).sqrt() - 1.0;
            let ring_band = 1.0 - ((ring_dist.abs() * 14.0) - 0.18).clamp(0.0, 1.0);
            let back_ring = ey < 0.0;

            // Planet sphere
            let planet_d = (rx * rx + ry * ry).sqrt() - 0.21;
            let planet_a = (0.5 - planet_d * s).clamp(0.0, 1.0);

            if back_ring && ring_band > 0.0 {
                let ra = ring_band * 0.85;
                r = r * (1.0 - ra) + 255.0 * ra;
                g = g * (1.0 - ra) + 242.0 * ra;
                b = b * (1.0 - ra) + 236.0 * ra;
            }

            if planet_a > 0.0 {
                // Highlighted cream-white sphere with subtle warm shadow
                let shade = ((rx + 0.08) * 1.4 + (ry + 0.08) * 1.6).clamp(0.0, 1.0);
                let pr = 255.0 - shade * 28.0;
                let pg = 250.0 - shade * 42.0;
                let pb = 240.0 - shade * 55.0;
                r = r * (1.0 - planet_a) + pr * planet_a;
                g = g * (1.0 - planet_a) + pg * planet_a;
                b = b * (1.0 - planet_a) + pb * planet_a;
            }

            if !back_ring && ring_band > 0.0 {
                let ra = ring_band * 0.95;
                r = r * (1.0 - ra) + 255.0 * ra;
                g = g * (1.0 - ra) + 255.0 * ra;
                b = b * (1.0 - ra) + 255.0 * ra;
            }

            // Little map pin dot on top-right
            let pin_d = ((rx - 0.14).powi(2) + (ry + 0.18).powi(2)).sqrt() - 0.065;
            let pin_a = (0.5 - pin_d * s).clamp(0.0, 1.0);
            if pin_a > 0.0 {
                r = r * (1.0 - pin_a) + 7.0 * pin_a;
                g = g * (1.0 - pin_a) + 145.0 * pin_a;
                b = b * (1.0 - pin_a) + 113.0 * pin_a;
            }

            let idx = (y * size + x) * 4;
            pixels[idx] = r.round().clamp(0.0, 255.0) as u8;
            pixels[idx + 1] = g.round().clamp(0.0, 255.0) as u8;
            pixels[idx + 2] = b.round().clamp(0.0, 255.0) as u8;
            pixels[idx + 3] = (bg_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    pixels
}

fn build_bmp_dib(size: usize, rgba: &[u8]) -> Vec<u8> {
    let mut dib = Vec::with_capacity(40 + size * size * 4 + size * ((size + 31) / 32) * 4);
    // BITMAPINFOHEADER (40 bytes)
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&(size as i32).to_le_bytes());
    dib.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // color + mask
    dib.extend_from_slice(&1u16.to_le_bytes()); // planes
    dib.extend_from_slice(&32u16.to_le_bytes()); // bpp
    dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    dib.extend_from_slice(&((size * size * 4) as u32).to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());

    // Bottom-up BGRA
    for y in (0..size).rev() {
        for x in 0..size {
            let i = (y * size + x) * 4;
            dib.push(rgba[i + 2]);
            dib.push(rgba[i + 1]);
            dib.push(rgba[i]);
            dib.push(rgba[i + 3]);
        }
    }
    // AND mask (all zero, alpha channel handles transparency)
    let mask_row = ((size + 31) / 32) * 4;
    dib.extend(std::iter::repeat_n(0u8, mask_row * size));
    dib
}

fn write_ico(path: &PathBuf, sizes: &[usize]) {
    let mut images: Vec<(usize, Vec<u8>)> = Vec::new();
    for &sz in sizes {
        let rgba = render_icon_rgba(sz);
        images.push((sz, build_bmp_dib(sz, &rgba)));
    }

    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // ICO type
    out.extend_from_slice(&(images.len() as u16).to_le_bytes());

    let mut offset = 6u32 + (images.len() as u32) * 16;
    for (sz, data) in &images {
        out.push(if *sz >= 256 { 0 } else { *sz as u8 });
        out.push(if *sz >= 256 { 0 } else { *sz as u8 });
        out.push(0);
        out.push(0);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in &images {
        out.extend_from_slice(data);
    }
    fs::write(path, out).expect("write procedural icon");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));

    // Write a 64x64 top-down BGRA copy for GPUI's custom titlebar icon.
    let mut icon_bgra = render_icon_rgba(64);
    for px_chunk in icon_bgra.as_chunks_mut::<4>().0 {
        px_chunk.swap(0, 2);
    }
    fs::write(out_dir.join("ppmap_icon_64.bgra"), icon_bgra).expect("write titlebar icon");

    if env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let ico_path = out_dir.join("ppmap_generated.ico");
        write_ico(&ico_path, &[16, 32, 48, 128]);
        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_path.to_str().expect("ico path"));
        res.set("ProductName", "PPMap");
        res.set("FileDescription", "PetitPlanet Resource Map");
        let manifest_path = out_dir.join("ppmap_generated.manifest");
        fs::write(
            &manifest_path,
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false" />
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}" />
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
      <heapType xmlns="http://schemas.microsoft.com/SMI/2020/WindowsSettings">SegmentHeap</heapType>
    </windowsSettings>
  </application>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity
        type="win32"
        name="Microsoft.Windows.Common-Controls"
        version="6.0.0.0"
        processorArchitecture="*"
        publicKeyToken="6595b64144ccf1df"
      />
    </dependentAssembly>
  </dependency>
</assembly>
"#,
        )
        .expect("write procedural manifest");
        res.set_manifest_file(manifest_path.to_str().expect("manifest path"));
        if let Err(e) = res.compile() {
            println!("cargo:warning=winresource skipped: {e}");
        }
    }
}
