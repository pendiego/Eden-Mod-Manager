//! Cache de miniaturas com limite: `img(url)` sozinho guarda cada imagem decodificada para sempre.
//! Todo `img(url)` da interface recebe `.image_cache(&self.thumbs)`.

use std::collections::HashMap;
use std::sync::Arc;

use gpui_kit::{App, Image, ImageCache, ImageCacheError, ImageCacheItem, ImageFormat, RenderImage, Resource, Window, hash};

pub(crate) const MAX_THUMBS: usize = 128;

pub(crate) struct Thumbs<T = ImageCacheItem> {
    /// Item e o `tick` do último uso.
    items: HashMap<u64, (T, u64)>,
    tick: u64,
}

impl<T> Default for Thumbs<T> {
    fn default() -> Self {
        Self { items: HashMap::new(), tick: 0 }
    }
}

impl<T> Thumbs<T> {
    /// Marca `key` como usado agora (criando se faltar) e devolve o item que passou do limite, se houver.
    fn touch(&mut self, key: u64, make: impl FnOnce() -> T) -> Option<T> {
        self.tick += 1;
        let tick = self.tick;
        self.items.entry(key).or_insert_with(|| (make(), tick)).1 = tick;
        if self.items.len() <= MAX_THUMBS {
            return None;
        }
        let oldest = self.items.iter().min_by_key(|(_, (_, t))| *t).map(|(k, _)| *k)?;
        self.items.remove(&oldest).map(|(item, _)| item)
    }
}

fn drop_item(item: ImageCacheItem, window: &mut Window, cx: &mut App) {
    if let Some(Ok(image)) = item.get() {
        cx.drop_image(image, Some(window));
    }
}

impl Thumbs {
    /// Solta todas as miniaturas (troca de jogo).
    pub(crate) fn clear(&mut self, window: &mut Window, cx: &mut App) {
        for (_, (item, _)) in std::mem::take(&mut self.items) {
            drop_item(item, window, cx);
        }
    }
}

impl ImageCache for Thumbs {
    fn load(
        &mut self,
        resource: &Resource,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
        let key = hash(resource);
        if let Some(old) = self.touch(key, || ImageCacheItem::new(resource, cx)) {
            drop_item(old, window, cx);
        }
        self.items.get(&key)?.0.use_image(window)
    }
}

/// Capa de jogo (JPEG cru do backend) pronta para `img(..)`.
pub(crate) fn jpeg(bytes: Vec<u8>) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Jpeg, bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbs_never_pass_limit_and_evict_least_used() {
        let mut t = Thumbs::<u64>::default();
        for k in 0..MAX_THUMBS as u64 {
            assert_eq!(t.touch(k, || k), None);
        }
        // 0 volta a ser usado: o mais antigo passa a ser 1
        assert_eq!(t.touch(0, || unreachable!()), None);
        assert_eq!(t.touch(1000, || 1000), Some(1));
        assert!(t.items.contains_key(&0) && t.items.contains_key(&1000));
        for k in 2000..3000 {
            assert!(t.touch(k, || k).is_some());
            assert_eq!(t.items.len(), MAX_THUMBS);
        }
    }
}
