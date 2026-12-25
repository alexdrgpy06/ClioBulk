//! Validación de la extensión de salida.
//!
//! `image::DynamicImage::save` elige el formato por la extensión, y el scope de
//! Tauri solo valida la carpeta. Sin esta lista, una ruta de salida dentro del
//! scope podía terminar en `.exe`, `.bat`, `.sh`, `.desktop`, etc.

/// Extensiones de imagen que la app puede escribir.
pub const ALLOWED_OUTPUT_EXTENSIONS: &[&str] =
    &["jpg", "jpeg", "png", "webp", "tif", "tiff", "bmp"];

/// Devuelve `true` solo si `out_path` termina en una extensión de imagen permitida.
pub fn is_allowed_output_path(out_path: &str) -> bool {
    std::path::Path::new(out_path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| {
            let e = e.to_ascii_lowercase();
            ALLOWED_OUTPUT_EXTENSIONS.contains(&e.as_str())
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_image_extensions_case_insensitive() {
        for p in ["a.jpg", "b.JPEG", "c.png", "d.WebP", "e.tif", "f.tiff", "/x/y/g.bmp"] {
            assert!(is_allowed_output_path(p), "{p}");
        }
    }

    #[test]
    fn rejects_executables_scripts_and_missing_extension() {
        for p in ["a.exe", "b.bat", "c.sh", "d.desktop", "e.jpg.exe", "noext", "dir/", ".png"] {
            assert!(!is_allowed_output_path(p), "{p}");
        }
    }
}
