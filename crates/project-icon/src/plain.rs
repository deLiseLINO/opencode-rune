use super::{AdaptedKey, Icons, Palette, Shown};
use rune::{El, SurfaceFit, el};

fn clear_edges(rgba: &[u8], side: u32) -> bool {
    let n = side as usize;
    if n < 4 || rgba.len() < n * n * 4 {
        return false;
    }
    let clear = |x: usize, y: usize| rgba[(y * n + x) * 4 + 3] < 16;
    [0, n / 2, n - 1].into_iter().all(|x| clear(x, 0) && clear(x, n - 1))
        && clear(0, n / 2)
        && clear(n - 1, n / 2)
}

impl Shown {
    // Unlike packages/ui/src/data-display/project-avatar/project-avatar.css, let the row show
    // through transparent artwork. Check edge midpoints too: rounded tiles have clear corners.
    pub(super) fn frameless(&self, pal: &Palette) -> bool {
        if pal.forced {
            return false;
        }
        let src = match self {
            Self::Tile(_, src) | Self::Vector(_, _, src) => src,
            Self::Mark(..) => return false,
        };
        let (w, h) = src.dimensions();
        w == h && clear_edges(src.as_raw(), w)
    }
}

impl Icons {
    pub(super) fn plain_icon(&self, pal: &Palette, shown: &Shown, size: f32) -> Option<El> {
        if !shown.frameless(pal) {
            return None;
        }
        let image = match shown {
            Shown::Tile(img, src) => self.adapted_image(AdaptedKey::Raster(img.id()), src, pal.dark).unwrap_or_else(|| img.clone()),
            Shown::Vector(bytes, hash, src) => self.adapted_image(AdaptedKey::Vector(*hash), src, pal.dark).unwrap_or_else(|| self.vector(bytes, *hash, size)),
            Shown::Mark(..) => return None,
        };
        Some(el().key("image").size(size, size).pixels_fit(image.pixels(), SurfaceFit::Fill))
    }
}
