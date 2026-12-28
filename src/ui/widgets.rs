//! Peças comuns a todas as telas. Cores vêm de `Pal`; medidas, dos tokens de `theme`.

use std::sync::{Arc, LazyLock};
use std::time::Duration;

use gpui_kit::accesskit::{Role, Toggled};
use gpui_kit::component::button::{Button, ButtonCustomVariant, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable as _, Icon, Sizable as _, Size};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, AnyView, App, Div, ElementId, Entity, FontWeight, Hsla, Image,
    ImageFormat, InteractiveElement as _, IntoElement, ObjectFit, ParentElement as _, SharedString,
    Stateful, StatefulInteractiveElement as _, Styled as _, StyledImage as _, Window,
    div, ease_in_out, img, px, relative,
};

use super::theme::{Pal, clear, dim, font, radius, sp, u, zoom};

// ---------------------------------------------------------------- ícones

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ico {
    Mods,
    Nsz,
    Search,
    Refresh,
    Folder,
    Plus,
    Chev,
    Play,
    Check,
    X,
    Alert,
    Settings,
    Eye,
    Heart,
    Help,
    Update,
    Trash,
    Save,
    Down,
    UpDown,
    More,
    External,
    ArrowUp,
    ArrowLeft,
    ArrowRight,
    Info,
    Star,
    Gamepad,
    Toggle,
    Sliders,
    Package,
    Flag,
    Wrench,
    Puzzle,
    Zip,
    Picture,
}

/// Ícone Phosphor (MIT): só o corpo do SVG, `viewBox` de 256.
macro_rules! ph {
    ($body:literal) => {
        LazyLock::new(|| {
            Icon::default().data(
                concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">"#, $body, "</svg>").as_bytes(),
            )
        })
    };
}

// `Icon` guarda os bytes num `Arc`: clonar não copia o SVG.
static MODS: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M104 40H56a16 16 0 0 0-16 16v48a16 16 0 0 0 16 16h48a16 16 0 0 0 16-16V56a16 16 0 0 0-16-16m0 64H56V56h48zm96-64h-48a16 16 0 0 0-16 16v48a16 16 0 0 0 16 16h48a16 16 0 0 0 16-16V56a16 16 0 0 0-16-16m0 64h-48V56h48zm-96 32H56a16 16 0 0 0-16 16v48a16 16 0 0 0 16 16h48a16 16 0 0 0 16-16v-48a16 16 0 0 0-16-16m0 64H56v-48h48zm96-64h-48a16 16 0 0 0-16 16v48a16 16 0 0 0 16 16h48a16 16 0 0 0 16-16v-48a16 16 0 0 0-16-16m0 64h-48v-48h48z"/>"#);
static NSZ: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M230.91 172a8 8 0 0 1-2.91 10.91l-96 56a8 8 0 0 1-8.06 0l-96-56A8 8 0 0 1 36 169.09l92 53.65l92-53.65a8 8 0 0 1 10.91 2.91M220 121.09l-92 53.65l-92-53.65a8 8 0 0 0-8 13.82l96 56a8 8 0 0 0 8.06 0l96-56a8 8 0 1 0-8.06-13.82M24 80a8 8 0 0 1 4-6.91l96-56a8 8 0 0 1 8.06 0l96 56a8 8 0 0 1 0 13.82l-96 56a8 8 0 0 1-8.06 0l-96-56A8 8 0 0 1 24 80m23.88 0L128 126.74L208.12 80L128 33.26Z"/>"#);
static SEARCH: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="m229.66 218.34l-50.07-50.06a88.11 88.11 0 1 0-11.31 11.31l50.06 50.07a8 8 0 0 0 11.32-11.32M40 112a72 72 0 1 1 72 72a72.08 72.08 0 0 1-72-72"/>"#);
static REFRESH: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M224 48v48a8 8 0 0 1-8 8h-48a8 8 0 0 1 0-16h28.69l-14.63-14.63a79.56 79.56 0 0 0-56.13-23.43h-.45a79.52 79.52 0 0 0-55.89 22.77a8 8 0 0 1-11.18-11.44a96 96 0 0 1 135 .79L208 76.69V48a8 8 0 0 1 16 0m-37.59 135.29a80 80 0 0 1-112.47-.66L59.31 168H88a8 8 0 0 0 0-16H40a8 8 0 0 0-8 8v48a8 8 0 0 0 16 0v-28.69l14.63 14.63A95.43 95.43 0 0 0 130 222.06h.53a95.36 95.36 0 0 0 67.07-27.33a8 8 0 0 0-11.18-11.44Z"/>"#);
static FOLDER: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M216 72h-84.69L104 44.69A15.86 15.86 0 0 0 92.69 40H40a16 16 0 0 0-16 16v144.62A15.4 15.4 0 0 0 39.38 216h177.51A15.13 15.13 0 0 0 232 200.89V88a16 16 0 0 0-16-16M40 56h52.69l16 16H40Zm176 144H40V88h176Z"/>"#);
static PLUS: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M224 128a8 8 0 0 1-8 8h-80v80a8 8 0 0 1-16 0v-80H40a8 8 0 0 1 0-16h80V40a8 8 0 0 1 16 0v80h80a8 8 0 0 1 8 8"/>"#);
static CHEV: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="m181.66 133.66l-80 80a8 8 0 0 1-11.32-11.32L164.69 128L90.34 53.66a8 8 0 0 1 11.32-11.32l80 80a8 8 0 0 1 0 11.32"/>"#);
static PLAY: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M232.4 114.49L88.32 26.35a16 16 0 0 0-16.2-.3A15.86 15.86 0 0 0 64 39.87v176.26A15.94 15.94 0 0 0 80 232a16.07 16.07 0 0 0 8.36-2.35l144.04-88.14a15.81 15.81 0 0 0 0-27ZM80 215.94V40l143.83 88Z"/>"#);
static CHECK: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="m229.66 77.66l-128 128a8 8 0 0 1-11.32 0l-56-56a8 8 0 0 1 11.32-11.32L96 188.69L218.34 66.34a8 8 0 0 1 11.32 11.32"/>"#);
static X: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M205.66 194.34a8 8 0 0 1-11.32 11.32L128 139.31l-66.34 66.35a8 8 0 0 1-11.32-11.32L116.69 128L50.34 61.66a8 8 0 0 1 11.32-11.32L128 116.69l66.34-66.35a8 8 0 0 1 11.32 11.32L139.31 128Z"/>"#);
static ALERT: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M236.8 188.09L149.35 36.22a24.76 24.76 0 0 0-42.7 0L19.2 188.09a23.51 23.51 0 0 0 0 23.72A24.35 24.35 0 0 0 40.55 224h174.9a24.35 24.35 0 0 0 21.33-12.19a23.51 23.51 0 0 0 .02-23.72m-13.87 15.71a8.5 8.5 0 0 1-7.48 4.2H40.55a8.5 8.5 0 0 1-7.48-4.2a7.59 7.59 0 0 1 0-7.72l87.45-151.87a8.75 8.75 0 0 1 15 0l87.45 151.87a7.59 7.59 0 0 1-.04 7.72M120 144v-40a8 8 0 0 1 16 0v40a8 8 0 0 1-16 0m20 36a12 12 0 1 1-12-12a12 12 0 0 1 12 12"/>"#);
static SETTINGS: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M128 80a48 48 0 1 0 48 48a48.05 48.05 0 0 0-48-48m0 80a32 32 0 1 1 32-32a32 32 0 0 1-32 32m88-29.84q.06-2.16 0-4.32l14.92-18.64a8 8 0 0 0 1.48-7.06a107.2 107.2 0 0 0-10.88-26.25a8 8 0 0 0-6-3.93l-23.72-2.64q-1.48-1.56-3-3L186 40.54a8 8 0 0 0-3.94-6a107.7 107.7 0 0 0-26.25-10.87a8 8 0 0 0-7.06 1.49L130.16 40h-4.32L107.2 25.11a8 8 0 0 0-7.06-1.48a107.6 107.6 0 0 0-26.25 10.88a8 8 0 0 0-3.93 6l-2.64 23.76q-1.56 1.49-3 3L40.54 70a8 8 0 0 0-6 3.94a107.7 107.7 0 0 0-10.87 26.25a8 8 0 0 0 1.49 7.06L40 125.84v4.32L25.11 148.8a8 8 0 0 0-1.48 7.06a107.2 107.2 0 0 0 10.88 26.25a8 8 0 0 0 6 3.93l23.72 2.64q1.49 1.56 3 3L70 215.46a8 8 0 0 0 3.94 6a107.7 107.7 0 0 0 26.25 10.87a8 8 0 0 0 7.06-1.49L125.84 216q2.16.06 4.32 0l18.64 14.92a8 8 0 0 0 7.06 1.48a107.2 107.2 0 0 0 26.25-10.88a8 8 0 0 0 3.93-6l2.64-23.72q1.56-1.48 3-3l23.78-2.8a8 8 0 0 0 6-3.94a107.7 107.7 0 0 0 10.87-26.25a8 8 0 0 0-1.49-7.06Zm-16.1-6.5a74 74 0 0 1 0 8.68a8 8 0 0 0 1.74 5.48l14.19 17.73a91.6 91.6 0 0 1-6.23 15l-22.6 2.56a8 8 0 0 0-5.1 2.64a74 74 0 0 1-6.14 6.14a8 8 0 0 0-2.64 5.1l-2.51 22.58a91.3 91.3 0 0 1-15 6.23l-17.74-14.19a8 8 0 0 0-5-1.75h-.48a74 74 0 0 1-8.68 0a8 8 0 0 0-5.48 1.74l-17.78 14.2a91.6 91.6 0 0 1-15-6.23L82.89 187a8 8 0 0 0-2.64-5.1a74 74 0 0 1-6.14-6.14a8 8 0 0 0-5.1-2.64l-22.58-2.52a91.3 91.3 0 0 1-6.23-15l14.19-17.74a8 8 0 0 0 1.74-5.48a74 74 0 0 1 0-8.68a8 8 0 0 0-1.74-5.48L40.2 100.45a91.6 91.6 0 0 1 6.23-15L69 82.89a8 8 0 0 0 5.1-2.64a74 74 0 0 1 6.14-6.14A8 8 0 0 0 82.89 69l2.51-22.57a91.3 91.3 0 0 1 15-6.23l17.74 14.19a8 8 0 0 0 5.48 1.74a74 74 0 0 1 8.68 0a8 8 0 0 0 5.48-1.74l17.77-14.19a91.6 91.6 0 0 1 15 6.23L173.11 69a8 8 0 0 0 2.64 5.1a74 74 0 0 1 6.14 6.14a8 8 0 0 0 5.1 2.64l22.58 2.51a91.3 91.3 0 0 1 6.23 15l-14.19 17.74a8 8 0 0 0-1.74 5.53Z"/>"#);
static EYE: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M247.31 124.76c-.35-.79-8.82-19.58-27.65-38.41C194.57 61.26 162.88 48 128 48S61.43 61.26 36.34 86.35C17.51 105.18 9 124 8.69 124.76a8 8 0 0 0 0 6.5c.35.79 8.82 19.57 27.65 38.4C61.43 194.74 93.12 208 128 208s66.57-13.26 91.66-38.34c18.83-18.83 27.3-37.61 27.65-38.4a8 8 0 0 0 0-6.5M128 192c-30.78 0-57.67-11.19-79.93-33.25A133.5 133.5 0 0 1 25 128a133.3 133.3 0 0 1 23.07-30.75C70.33 75.19 97.22 64 128 64s57.67 11.19 79.93 33.25A133.5 133.5 0 0 1 231.05 128c-7.21 13.46-38.62 64-103.05 64m0-112a48 48 0 1 0 48 48a48.05 48.05 0 0 0-48-48m0 80a32 32 0 1 1 32-32a32 32 0 0 1-32 32"/>"#);
static HEART: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M178 40c-20.65 0-38.73 8.88-50 23.89C116.73 48.88 98.65 40 78 40a62.07 62.07 0 0 0-62 62c0 70 103.79 126.66 108.21 129a8 8 0 0 0 7.58 0C136.21 228.66 240 172 240 102a62.07 62.07 0 0 0-62-62m-50 174.8c-18.26-10.64-96-59.11-96-112.8a46.06 46.06 0 0 1 46-46c19.45 0 35.78 10.36 42.6 27a8 8 0 0 0 14.8 0c6.82-16.67 23.15-27 42.6-27a46.06 46.06 0 0 1 46 46c0 53.61-77.76 102.15-96 112.8"/>"#);
static HELP: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M140 180a12 12 0 1 1-12-12a12 12 0 0 1 12 12M128 72c-22.06 0-40 16.15-40 36v4a8 8 0 0 0 16 0v-4c0-11 10.77-20 24-20s24 9 24 20s-10.77 20-24 20a8 8 0 0 0-8 8v8a8 8 0 0 0 16 0v-.72c18.24-3.35 32-17.9 32-35.28c0-19.85-17.94-36-40-36m104 56A104 104 0 1 1 128 24a104.11 104.11 0 0 1 104 104m-16 0a88 88 0 1 0-88 88a88.1 88.1 0 0 0 88-88"/>"#);
static UPDATE: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M224 144v64a8 8 0 0 1-8 8H40a8 8 0 0 1-8-8v-64a8 8 0 0 1 16 0v56h160v-56a8 8 0 0 1 16 0m-101.66 5.66a8 8 0 0 0 11.32 0l40-40a8 8 0 0 0-11.32-11.32L136 124.69V32a8 8 0 0 0-16 0v92.69L93.66 98.34a8 8 0 0 0-11.32 11.32Z"/>"#);
static TRASH: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M216 48h-40v-8a24 24 0 0 0-24-24h-48a24 24 0 0 0-24 24v8H40a8 8 0 0 0 0 16h8v144a16 16 0 0 0 16 16h128a16 16 0 0 0 16-16V64h8a8 8 0 0 0 0-16M96 40a8 8 0 0 1 8-8h48a8 8 0 0 1 8 8v8H96Zm96 168H64V64h128Zm-80-104v64a8 8 0 0 1-16 0v-64a8 8 0 0 1 16 0m48 0v64a8 8 0 0 1-16 0v-64a8 8 0 0 1 16 0"/>"#);
static SAVE: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M219.31 72L184 36.69A15.86 15.86 0 0 0 172.69 32H48a16 16 0 0 0-16 16v160a16 16 0 0 0 16 16h160a16 16 0 0 0 16-16V83.31A15.86 15.86 0 0 0 219.31 72M168 208H88v-56h80Zm40 0h-24v-56a16 16 0 0 0-16-16H88a16 16 0 0 0-16 16v56H48V48h124.69L208 83.31ZM160 72a8 8 0 0 1-8 8H96a8 8 0 0 1 0-16h56a8 8 0 0 1 8 8"/>"#);
static DOWN: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="m213.66 101.66l-80 80a8 8 0 0 1-11.32 0l-80-80a8 8 0 0 1 11.32-11.32L128 164.69l74.34-74.35a8 8 0 0 1 11.32 11.32"/>"#);
static UPDOWN: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M181.66 170.34a8 8 0 0 1 0 11.32l-48 48a8 8 0 0 1-11.32 0l-48-48a8 8 0 0 1 11.32-11.32L128 212.69l42.34-42.35a8 8 0 0 1 11.32 0m-96-84.68L128 43.31l42.34 42.35a8 8 0 0 0 11.32-11.32l-48-48a8 8 0 0 0-11.32 0l-48 48a8 8 0 0 0 11.32 11.32"/>"#);
static MORE: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M140 128a12 12 0 1 1-12-12a12 12 0 0 1 12 12m56-12a12 12 0 1 0 12 12a12 12 0 0 0-12-12m-136 0a12 12 0 1 0 12 12a12 12 0 0 0-12-12"/>"#);
static EXTERNAL: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M224 104a8 8 0 0 1-16 0V59.32l-66.33 66.34a8 8 0 0 1-11.32-11.32L196.68 48H152a8 8 0 0 1 0-16h64a8 8 0 0 1 8 8Zm-40 24a8 8 0 0 0-8 8v72H48V80h72a8 8 0 0 0 0-16H48a16 16 0 0 0-16 16v128a16 16 0 0 0 16 16h128a16 16 0 0 0 16-16v-72a8 8 0 0 0-8-8"/>"#);
static ARROWUP: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M128 24a104 104 0 1 0 104 104A104.11 104.11 0 0 0 128 24m0 192a88 88 0 1 1 88-88a88.1 88.1 0 0 1-88 88m37.66-101.66a8 8 0 0 1-11.32 11.32L136 107.31V168a8 8 0 0 1-16 0v-60.69l-18.34 18.35a8 8 0 0 1-11.32-11.32l32-32a8 8 0 0 1 11.32 0Z"/>"#);
static ARROWLEFT: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M224 128a8 8 0 0 1-8 8H59.31l58.35 58.34a8 8 0 0 1-11.32 11.32l-72-72a8 8 0 0 1 0-11.32l72-72a8 8 0 0 1 11.32 11.32L59.31 120H216a8 8 0 0 1 8 8"/>"#);
static ARROWRIGHT: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="m221.66 133.66l-72 72a8 8 0 0 1-11.32-11.32L196.69 136H40a8 8 0 0 1 0-16h156.69l-58.35-58.34a8 8 0 0 1 11.32-11.32l72 72a8 8 0 0 1 0 11.32"/>"#);
static INFO: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M128 24a104 104 0 1 0 104 104A104.11 104.11 0 0 0 128 24m0 192a88 88 0 1 1 88-88a88.1 88.1 0 0 1-88 88m16-40a8 8 0 0 1-8 8a16 16 0 0 1-16-16v-40a8 8 0 0 1 0-16a16 16 0 0 1 16 16v40a8 8 0 0 1 8 8m-32-92a12 12 0 1 1 12 12a12 12 0 0 1-12-12"/>"#);
static STAR: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="m234.29 114.85l-45 38.83L203 211.75a16.4 16.4 0 0 1-24.5 17.82L128 198.49l-50.53 31.08A16.4 16.4 0 0 1 53 211.75l13.76-58.07l-45-38.83A16.46 16.46 0 0 1 31.08 86l59-4.76l22.76-55.08a16.36 16.36 0 0 1 30.27 0l22.75 55.08l59 4.76a16.46 16.46 0 0 1 9.37 28.86Z"/>"#);
static GAMEPAD: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M176 112h-24a8 8 0 0 1 0-16h24a8 8 0 0 1 0 16m-72-16h-8v-8a8 8 0 0 0-16 0v8h-8a8 8 0 0 0 0 16h8v8a8 8 0 0 0 16 0v-8h8a8 8 0 0 0 0-16m137.48 104.65a36 36 0 0 1-54.94 4.81c-.12-.12-.24-.24-.35-.37L146.48 160h-37l-39.67 45.09l-.35.37A36.08 36.08 0 0 1 44 216a36 36 0 0 1-35.44-42.25a.7.7 0 0 1 0-.14l16.37-84.09A59.88 59.88 0 0 1 83.89 40H172a60.08 60.08 0 0 1 59 49.25v.18l16.37 84.17a.7.7 0 0 1 0 .14a35.74 35.74 0 0 1-5.89 26.91M172 144a44 44 0 0 0 0-88H83.89a43.9 43.9 0 0 0-43.21 36.37v.13L24.3 176.59A20 20 0 0 0 58 194.3l41.92-47.59a8 8 0 0 1 6-2.71Zm59.7 32.59l-8.74-45A60 60 0 0 1 172 160h-4.2l30.2 34.31a20.09 20.09 0 0 0 17.46 5.39a20 20 0 0 0 16.23-23.11Z"/>"#);
static TOGGLE: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M176 56H80a72 72 0 0 0 0 144h96a72 72 0 0 0 0-144m0 128H80a56 56 0 0 1 0-112h96a56 56 0 0 1 0 112m0-96a40 40 0 1 0 40 40a40 40 0 0 0-40-40m0 64a24 24 0 1 1 24-24a24 24 0 0 1-24 24"/>"#);
static SLIDERS: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M40 88h33a32 32 0 0 0 62 0h81a8 8 0 0 0 0-16h-81a32 32 0 0 0-62 0H40a8 8 0 0 0 0 16m64-24a16 16 0 1 1-16 16a16 16 0 0 1 16-16m112 104h-17a32 32 0 0 0-62 0H40a8 8 0 0 0 0 16h97a32 32 0 0 0 62 0h17a8 8 0 0 0 0-16m-48 24a16 16 0 1 1 16-16a16 16 0 0 1-16 16"/>"#);
static PACKAGE: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="m223.68 66.15l-88-48.15a15.88 15.88 0 0 0-15.36 0l-88 48.17a16 16 0 0 0-8.32 14v95.64a16 16 0 0 0 8.32 14l88 48.17a15.88 15.88 0 0 0 15.36 0l88-48.17a16 16 0 0 0 8.32-14V80.18a16 16 0 0 0-8.32-14.03M128 32l80.34 44l-29.77 16.3l-80.35-44Zm0 88L47.66 76l33.9-18.56l80.34 44ZM40 90l80 43.78v85.79l-80-43.75Zm176 85.78l-80 43.79v-85.75l32-17.51V152a8 8 0 0 0 16 0v-44.45L216 90v85.77Z"/>"#);
static FLAG: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M42.76 50A8 8 0 0 0 40 56v168a8 8 0 0 0 16 0v-44.23c26.79-21.16 49.87-9.75 76.45 3.41c16.4 8.11 34.06 16.85 53 16.85c13.93 0 28.54-4.75 43.82-18a8 8 0 0 0 2.76-6V56a8 8 0 0 0-13.27-6c-28 24.23-51.72 12.49-79.21-1.12C111.07 34.76 78.78 18.79 42.76 50M216 172.25c-26.79 21.16-49.87 9.74-76.45-3.41c-25-12.35-52.81-26.13-83.55-8.4V59.79c26.79-21.16 49.87-9.75 76.45 3.4c25 12.35 52.82 26.13 83.55 8.4Z"/>"#);
static WRENCH: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M226.76 69a8 8 0 0 0-12.84-2.88l-40.3 37.19l-17.23-3.7l-3.7-17.23l37.19-40.3A8 8 0 0 0 187 29.24A72 72 0 0 0 88 96a72.3 72.3 0 0 0 6 28.94L33.79 177c-.15.12-.29.26-.43.39a32 32 0 0 0 45.26 45.26c.13-.13.27-.28.39-.42L131.06 162A72 72 0 0 0 232 96a71.6 71.6 0 0 0-5.24-27M160 152a56.14 56.14 0 0 1-27.07-7a8 8 0 0 0-9.92 1.77l-55.9 64.74a16 16 0 0 1-22.62-22.62L109.18 133a8 8 0 0 0 1.77-9.93a56 56 0 0 1 58.36-82.31l-31.2 33.81a8 8 0 0 0-1.94 7.1l5.66 26.33a8 8 0 0 0 6.14 6.14l26.35 5.66a8 8 0 0 0 7.1-1.94l33.81-31.2A56.06 56.06 0 0 1 160 152"/>"#);
static PUZZLE: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M220.27 158.54a8 8 0 0 0-7.7-.46a20 20 0 1 1 0-36.16a8 8 0 0 0 11.43-7.23V72a16 16 0 0 0-16-16h-36.22a35 35 0 0 0 .22-4a36.1 36.1 0 0 0-11.36-26.24a36 36 0 0 0-60.55 23.62a36.6 36.6 0 0 0 .14 6.62H64a16 16 0 0 0-16 16v32.22a35 35 0 0 0-4-.22a36.12 36.12 0 0 0-26.24 11.36a35.7 35.7 0 0 0-9.69 27a36.08 36.08 0 0 0 33.31 33.6a35.7 35.7 0 0 0 6.62-.14V208a16 16 0 0 0 16 16h144a16 16 0 0 0 16-16v-42.69a8 8 0 0 0-3.73-6.77M208 208H64v-42.69a8 8 0 0 0-11.43-7.23a20 20 0 1 1 0-36.16A8 8 0 0 0 64 114.69V72h46.69a8 8 0 0 0 7.23-11.43a20 20 0 1 1 36.16 0A8 8 0 0 0 161.31 72H208v32.23a35.7 35.7 0 0 0-6.62-.14A36 36 0 0 0 204 176a35 35 0 0 0 4-.22Z"/>"#);
static ZIP: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M184 144h-16a8 8 0 0 0-8 8v56a8 8 0 0 0 16 0v-8h8a28 28 0 0 0 0-56m0 40h-8v-24h8a12 12 0 0 1 0 24m-48-32v56a8 8 0 0 1-16 0v-56a8 8 0 0 1 16 0m-40 56a8 8 0 0 1-8 8H56a8 8 0 0 1-7-12l25.16-44H56a8 8 0 0 1 0-16h32a8 8 0 0 1 7 12l-25.21 44H88a8 8 0 0 1 8 8M213.66 82.34l-56-56A8 8 0 0 0 152 24H56a16 16 0 0 0-16 16v72a8 8 0 0 0 16 0V40h88v48a8 8 0 0 0 8 8h48v16a8 8 0 0 0 16 0V88a8 8 0 0 0-2.34-5.66M160 80V51.31L188.69 80Z"/>"#);
static PICTURE: LazyLock<Icon> = ph!(r#"<path fill="currentColor" d="M216 40H40a16 16 0 0 0-16 16v144a16 16 0 0 0 16 16h176a16 16 0 0 0 16-16V56a16 16 0 0 0-16-16m0 16v102.75l-26.07-26.06a16 16 0 0 0-22.63 0l-20 20l-44-44a16 16 0 0 0-22.62 0L40 149.37V56ZM40 172l52-52l80 80H40Zm176 28h-21.37l-36-36l20-20L216 181.38zm-72-100a12 12 0 1 1 12 12a12 12 0 0 1-12-12"/>"#);

/// Ícone com a cor do texto. Fora de botão, dar o tamanho com `.size(u(16.))`; dentro, o botão decide.
pub(crate) fn icon(i: Ico) -> Icon {
    let icon: &Icon = match i {
        Ico::Mods => &MODS,
        Ico::Nsz => &NSZ,
        Ico::Search => &SEARCH,
        Ico::Refresh => &REFRESH,
        Ico::Folder => &FOLDER,
        Ico::Plus => &PLUS,
        Ico::Chev => &CHEV,
        Ico::Play => &PLAY,
        Ico::Check => &CHECK,
        Ico::X => &X,
        Ico::Alert => &ALERT,
        Ico::Settings => &SETTINGS,
        Ico::Eye => &EYE,
        Ico::Heart => &HEART,
        Ico::Help => &HELP,
        Ico::Update => &UPDATE,
        Ico::Trash => &TRASH,
        Ico::Save => &SAVE,
        Ico::Down => &DOWN,
        Ico::UpDown => &UPDOWN,
        Ico::More => &MORE,
        Ico::External => &EXTERNAL,
        Ico::ArrowUp => &ARROWUP,
        Ico::ArrowLeft => &ARROWLEFT,
        Ico::ArrowRight => &ARROWRIGHT,
        Ico::Info => &INFO,
        Ico::Star => &STAR,
        Ico::Gamepad => &GAMEPAD,
        Ico::Toggle => &TOGGLE,
        Ico::Sliders => &SLIDERS,
        Ico::Package => &PACKAGE,
        Ico::Flag => &FLAG,
        Ico::Wrench => &WRENCH,
        Ico::Puzzle => &PUZZLE,
        Ico::Zip => &ZIP,
        Ico::Picture => &PICTURE,
    };
    icon.clone()
}

/// Logotipo embutido no exe, para `img(logo())`.
pub(crate) fn logo() -> Arc<Image> {
    static LOGO: LazyLock<Arc<Image>> =
        LazyLock::new(|| Arc::new(Image::from_bytes(ImageFormat::Png, include_bytes!("../../assets/logo.png").to_vec())));
    LOGO.clone()
}

/// Indicador de espera; `size` acompanha o zoom.
pub(crate) fn spinner(size: f32, cx: &App) -> Spinner {
    Spinner::new().with_size(Size::Size(px(size * zoom(cx))))
}

// ---------------------------------------------------------------- botões

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Default,
    Primary,
    /// Contorno, sem fundo.
    Outline,
    /// Ação de atualizar.
    Warn,
    Ghost,
    Danger,
    Link,
    /// Só ícone: sempre com `.tooltip(..)` e `.accessibility_label(..)`.
    Icon,
}

/// `(fundo, texto, hover, texto no hover)`.
fn custom(id: impl Into<ElementId>, c: (Hsla, Hsla, Hsla, Hsla), cx: &App) -> Button {
    let (bg, fg, hover, hover_fg) = c;
    let variant = ButtonCustomVariant::new(cx).foreground(fg).hover(hover).hover_foreground(hover_fg).active(hover);
    Button::new(id).custom(variant).rounded(px(radius::MD * zoom(cx))).bg(bg).text_color(fg)
}

/// Botão do app (32 px). O rótulo vai em `.label(..)`, o ícone em `.lead(Ico)`; para desativar, `.off(cond)`.
pub(crate) fn btn(id: impl Into<ElementId>, kind: Kind, p: &Pal, cx: &App) -> Button {
    let colors = match kind {
        Kind::Default => (p.badge, p.fg, p.ghost_hover, p.fg),
        Kind::Primary => (p.primary, p.on_primary, p.primary.opacity(0.9), p.on_primary),
        Kind::Outline => (clear(), p.fg, p.ghost, p.fg),
        Kind::Warn => (p.badge, p.warn_fg, p.ghost_hover, p.warn_fg),
        Kind::Ghost | Kind::Icon => (clear(), p.muted, p.ghost, p.fg),
        Kind::Danger => (clear(), p.danger, p.danger_bg, p.danger),
        Kind::Link => (clear(), p.fg_soft, clear(), p.fg),
    };
    let b = custom(id, colors, cx);
    // o kit fixa o texto pelo `Size`: `Small` dá ~12 px; `Size::Size(n)` dá texto de 14 px e ícone de 0,75n
    let text = |b: Button| b.small().h(u(dim::CONTROL)).px(u(sp::LG)).font_weight(FontWeight::SEMIBOLD);
    match kind {
        Kind::Default | Kind::Primary | Kind::Warn | Kind::Ghost | Kind::Danger => text(b),
        Kind::Outline => text(b).font_weight(FontWeight::MEDIUM).border_1().border_color(p.border),
        Kind::Icon => b.with_size(Size::Size(px(dim::ICON / 0.75 * zoom(cx)))).size(u(dim::ICON_BTN)),
        Kind::Link => b.small().h(u(18.)).px(px(0.)).underline(),
    }
}

/// Botão de 40 px, com texto de 14 px e ícone de 16 px.
pub(crate) fn btn_lg(id: impl Into<ElementId>, kind: Kind, p: &Pal, cx: &App) -> Button {
    let (px_, weight) = match kind {
        Kind::Outline => (sp::XL, FontWeight::NORMAL),
        Kind::Ghost => (sp::XL, FontWeight::SEMIBOLD),
        _ => (sp::X3, FontWeight::SEMIBOLD),
    };
    btn(id, kind, p, cx)
        .with_size(Size::Size(px(dim::ICON / 0.75 * zoom(cx))))
        .h(u(dim::CONTROL_LG))
        .px(u(px_))
        .font_weight(weight)
}

/// Pílula de filtro que liga e desliga.
pub(crate) fn chip(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, p: &Pal, cx: &App) -> Button {
    let label = label.into();
    let colors = if on {
        (p.primary, p.on_primary, p.primary.opacity(0.9), p.on_primary)
    } else {
        (clear(), p.muted, p.ghost, p.fg)
    };
    custom(id, colors, cx)
        .h(u(dim::CONTROL))
        .px(u(sp::LG))
        .rounded_full()
        .border_1()
        .border_color(if on { p.primary } else { p.border })
        .toggled(on)
        .accessibility_label(label.clone())
        .child(div().text_size(u(font::SM)).font_weight(FontWeight::MEDIUM).child(label))
}

/// Aba com contagem (número ou `spinner`). Quem chama põe `.on_click` (e `.test_support()` para testes).
pub(crate) fn tab(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    n: impl IntoElement,
    on: bool,
    p: &Pal,
) -> Stateful<Div> {
    let (label, focus, hover) = (label.into(), p.focus, p.fg);
    div()
        .id(id)
        .role(Role::Tab)
        .aria_label(label.clone())
        .aria_selected(on)
        .tab_index(0)
        .flex()
        .flex_col()
        .flex_none()
        .justify_between()
        .h(u(dim::NAV_W - sp::LG))
        .border_1()
        .border_color(clear())
        .cursor_pointer()
        .text_color(if on { p.fg } else { p.muted })
        .hover(move |s| s.text_color(hover))
        .focus_visible(move |s| s.border_color(focus))
        .child(div())
        .child(
            div()
                .flex()
                .items_center()
                .gap(u(sp::MD))
                .child(div().font_weight(FontWeight::MEDIUM).child(label))
                .child(div().text_size(u(font::SM)).text_color(p.muted).child(n)),
        )
        .child(div().h(u(sp::XXS)).when(on, |d| d.bg(p.fg)))
}

/// Chave liga/desliga. Quem chama põe `.on_click`; desativada: `.opacity(0.4)` sem `on_click`.
pub(crate) fn switch(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, p: &Pal) -> Stateful<Div> {
    let (track, thumb) = if on { (p.primary, p.on_primary) } else { (p.sel, p.muted) };
    let focus = p.focus;
    div()
        .id(id)
        .role(Role::Switch)
        .aria_label(label.into())
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .tab_index(0)
        .relative()
        .flex_none()
        .w(u(dim::SWITCH_W))
        .h(u(dim::SWITCH_H))
        .rounded_full()
        .bg(track)
        .border_1()
        .border_color(clear())
        .cursor_pointer()
        .focus_visible(move |s| s.border_color(focus))
        .child(
            // posições descontam a borda de 1 px do foco
            div()
                .absolute()
                .top(u(1.))
                .left(u(if on { 15. } else { 1. }))
                .size(u(dim::ICON_MD))
                .rounded_full()
                .bg(thumb),
        )
}

/// Item da coluna de seções (Ajustes e Guia).
pub(crate) fn nav_item(
    id: impl Into<ElementId>,
    i: Ico,
    label: impl Into<SharedString>,
    on: bool,
    p: &Pal,
) -> Stateful<Div> {
    let (label, focus, hover) = (label.into(), p.focus, if on { p.sel } else { p.ghost });
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .aria_selected(on)
        .tab_index(0)
        .flex()
        .flex_none()
        .items_center()
        .gap(u(sp::MD))
        .w_full()
        .h(u(dim::CONTROL))
        .px(u(sp::LG))
        .rounded(u(radius::MD))
        .border_1()
        .border_color(clear())
        .cursor_pointer()
        .text_size(u(font::MD))
        .font_weight(FontWeight::MEDIUM)
        .text_color(if on { p.fg } else { p.muted })
        .when(on, |d| d.bg(p.sel))
        .hover(move |s| s.bg(hover))
        .focus_visible(move |s| s.border_color(focus))
        .child(icon(i).size(u(dim::ICON_MD)))
        .child(label)
}

/// Linha de ajuste: título e subtítulo à esquerda; os controles entram com `.child(..)`.
pub(crate) fn setting_row(title: impl IntoElement, sub: Option<String>, last: bool, p: &Pal) -> Div {
    div()
        .flex()
        .items_center()
        .gap(u(sp::MD))
        .min_h(u(dim::COVER))
        .px(u(sp::XL))
        .py(u(sp::MD))
        .when(!last, |d| d.border_b_1().border_color(p.border_soft))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(u(sp::XS))
                .child(div().flex().items_center().gap(u(sp::MD)).font_weight(FontWeight::SEMIBOLD).child(title))
                .children(sub.map(|s| div().text_size(u(font::SM)).text_color(p.muted).child(s))),
        )
}

/// Faixa de destaque com ícone e texto; os botões entram com `.child(..)`.
pub(crate) fn callout(i: Ico, text: impl IntoElement, p: &Pal) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(u(sp::MD))
        .min_h(u(56.))
        .px(u(sp::XL))
        .py(u(sp::MD))
        .rounded(u(radius::LG))
        .bg(p.warn_bg)
        .border_1()
        .border_color(p.warn_border)
        .font_weight(FontWeight::MEDIUM)
        .child(icon(i).size(u(dim::ICON_NAV)).text_color(p.warn_fg))
        .child(div().flex_1().min_w_0().child(text))
}

pub(crate) trait BtnExt {
    /// Ícone de 14 px antes do rótulo, a 8 px dele.
    fn lead(self, i: Ico) -> Self;
    /// Desativa também com opacidade (o kit só trocaria a cor do texto).
    fn off(self, disabled: bool) -> Self;
}

impl BtnExt for Button {
    fn lead(self, i: Ico) -> Self {
        self.icon(icon(i).size(u(dim::ICON_MD)).mr(u(sp::XS)))
    }

    fn off(self, disabled: bool) -> Self {
        self.disabled(disabled).when(disabled, |b| b.opacity(0.4))
    }
}

/// Grupo de escolhas; os filhos são `seg_btn`.
pub(crate) fn seg(id: impl Into<ElementId>, label: impl Into<SharedString>, p: &Pal) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Group)
        .aria_label(label)
        .flex()
        .flex_none()
        .gap(u(sp::XXS))
        .p(u(sp::XXS))
        .rounded(u(radius::MD))
        .bg(p.input)
        .border_1()
        .border_color(p.border)
}

/// Escolha dentro de `seg`.
pub(crate) fn seg_btn(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool, p: &Pal, cx: &App) -> Button {
    let fg = if on { p.fg } else { p.muted };
    btn(id, Kind::Ghost, p, cx)
        .label(label)
        .toggled(on)
        .rounded(px((radius::MD - sp::XXS) * zoom(cx)))
        .h(u(dim::SEGMENT))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .when(on, |b| b.bg(p.sel))
}

// ---------------------------------------------------------------- campos e selos

fn field(p: &Pal) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(u(sp::MD))
        .h(u(dim::CONTROL))
        .px(u(sp::LG))
        .rounded(u(radius::MD))
        .bg(p.input)
        .border_1()
        .border_color(p.border)
        .text_color(p.muted)
}

fn field_input(state: &Entity<InputState>, label: impl Into<SharedString>, p: &Pal) -> Div {
    div().flex_1().min_w_0().text_color(p.fg).child(
        Input::new(state)
            .appearance(false)
            .cleanable(true)
            .aria_label(label)
            .px(px(0.))
            .text_size(u(font::MD)),
    )
}

/// Campo de busca com lupa e botão de limpar. A largura é de quem chama.
pub(crate) fn search_box(state: &Entity<InputState>, label: impl Into<SharedString>, p: &Pal) -> Div {
    field(p).child(icon(Ico::Search).size(u(dim::ICON_MD))).child(field_input(state, label, p))
}

pub(crate) fn text_box(state: &Entity<InputState>, label: impl Into<SharedString>, p: &Pal) -> Div {
    field(p).child(field_input(state, label, p))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Tone {
    Plain,
    Ok,
    Warn,
}

pub(crate) fn badge(text: impl Into<SharedString>, tone: Tone, p: &Pal) -> Div {
    let (bg, fg) = match tone {
        Tone::Plain => (p.badge, p.fg_soft),
        Tone::Ok => (p.badge_ok, p.fg),
        Tone::Warn => (p.warn_bg, p.warn_fg),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(u(sp::XS))
        .h(u(dim::ICON_XL))
        .px(u(sp::MD))
        .rounded(u(radius::SM))
        .bg(bg)
        .text_color(fg)
        .text_size(u(font::XS))
        .font_weight(FontWeight::MEDIUM)
        .when(tone == Tone::Ok, |d| d.child(icon(Ico::Check).size(u(dim::ICON_SM))))
        .child(text.into())
}

/// Contador redondo ao lado dos títulos. Aceita número ou um `spinner`.
pub(crate) fn count(content: impl IntoElement, p: &Pal) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .min_w(u(18.))
        .h(u(18.))
        .px(u(sp::MD))
        .rounded_full()
        .bg(p.badge)
        .text_color(p.fg_soft)
        .text_size(u(font::XS))
        .font_weight(FontWeight::SEMIBOLD)
        .child(content)
}

/// Selo de estado sobre uma imagem.
pub(crate) fn flag(i: Option<Ico>, text: impl Into<SharedString>, bg: Hsla, p: &Pal) -> Div {
    div()
        .absolute()
        .top(u(sp::MD))
        .left(u(sp::MD))
        .flex()
        .items_center()
        .gap(u(sp::XS))
        .px(u(sp::MD))
        .py(u(sp::XS))
        .rounded(u(radius::SM))
        .bg(bg)
        .text_color(p.on_flag)
        .text_size(u(font::XS))
        .font_weight(FontWeight::SEMIBOLD)
        .children(i.map(|i| icon(i).size(u(dim::ICON_SM))))
        .child(text.into())
}

pub(crate) fn tag(text: impl Into<SharedString>, max_w: f32, p: &Pal) -> Div {
    div()
        .max_w(u(max_w))
        .truncate()
        .px(u(sp::MD))
        .rounded(u(radius::SM))
        .bg(p.badge)
        .text_size(u(font::XS))
        .font_weight(FontWeight::MEDIUM)
        .child(text.into())
}

pub(crate) fn stat(i: Ico, text: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .gap(u(sp::XS))
        .child(icon(i).size(u(dim::ICON_SM)))
        .child(text.into())
}

/// Pedaço de painel: linhas seguidas de uma lista virtual desenham juntas a mesma caixa.
pub(crate) fn panel_slice(first: bool, last: bool, p: &Pal) -> Div {
    div()
        .w_full()
        .bg(p.panel)
        .border_color(p.border)
        .border_l_1()
        .border_r_1()
        .when(first, |d| d.border_t_1().rounded_t(u(radius::LG)))
        .when(last, |d| d.border_b_1().rounded_b(u(radius::LG)))
}

pub(crate) fn panel(p: &Pal) -> Div {
    div().bg(p.panel).border_1().border_color(p.border).rounded(u(radius::LG))
}

/// Faixa de aviso: ícone e texto; botões entram com `.child(..)`. `Tone::Plain` não tem uso aqui.
pub(crate) fn notice(tone: Tone, text: impl IntoElement, p: &Pal) -> Div {
    let ok = tone == Tone::Ok;
    let (bg, border, fg, ico) =
        if ok { (p.ok_bg, p.ok, p.ok, Ico::Check) } else { (p.warn_bg, p.warn_border, p.warn_fg, Ico::Alert) };
    div()
        .flex()
        .items_start()
        .gap(u(sp::MD))
        .px(u(sp::LG))
        .py(u(sp::MD))
        .rounded(u(radius::MD))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_size(u(font::MD))
        .line_height(relative(1.45))
        .child(icon(ico).size(u(dim::ICON)).mt(u(sp::XXS)).text_color(fg))
        .child(div().flex_1().min_w_0().child(text))
}

/// Barra de progresso; `None` = duração desconhecida (trecho que vai e volta).
pub(crate) fn progress_track(id: impl Into<ElementId>, percent: Option<f32>, p: &Pal) -> Div {
    let fill = div().h_full().bg(p.fg);
    let fill: AnyElement = match percent {
        Some(v) => fill.w(relative((v / 100.).clamp(0., 1.))).into_any_element(),
        None => fill
            .w(relative(0.35))
            .with_animation(id, Animation::new(Duration::from_millis(2400)).repeat(), |d, t| {
                d.ml(relative(0.65 * ease_in_out(1. - (2. * t - 1.).abs())))
            })
            .into_any_element(),
    };
    div().w_full().h(u(sp::XS)).rounded_full().overflow_hidden().bg(p.border).child(fill)
}

/// Capa ou iniciais em um quadrado de `size` px.
pub(crate) fn avatar(cover: Option<Arc<Image>>, initials: String, size: f32, p: &Pal) -> Div {
    let r = if size == 56. || size == dim::COVER { radius::LG } else { radius::MD };
    let text = if size <= dim::AVATAR {
        font::XS
    } else if size == dim::COVER {
        font::LG
    } else {
        font::XL
    };
    let base = div().flex_none().size(u(size)).rounded(u(r));
    match cover {
        Some(cover) => base.child(img(cover).size_full().rounded(u(r)).object_fit(ObjectFit::Cover)),
        None => base
            .flex()
            .items_center()
            .justify_center()
            .bg(p.badge)
            .text_color(p.fg_soft)
            .text_size(u(text))
            .font_weight(FontWeight::MEDIUM)
            .child(initials),
    }
}

/// Quem chama dá o tamanho (`.size_full()`, `.flex_1()`).
pub(crate) fn empty_state(i: Ico, text: impl Into<SharedString>, p: &Pal) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(u(sp::MD))
        .text_color(p.muted)
        .child(icon(i).size(u(dim::ICON_LG)).opacity(0.6))
        .child(text.into())
}

/// Número de um passo; `on` destaca o atual.
pub(crate) fn step_number(n: usize, on: bool, p: &Pal) -> Div {
    let (bg, fg) = if on { (p.primary, p.on_primary) } else { (p.badge, p.fg_soft) };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(u(dim::ICON_LG))
        .rounded_full()
        .bg(bg)
        .text_color(fg)
        .text_size(u(font::MD))
        .font_weight(FontWeight::SEMIBOLD)
        .child(n.to_string())
}

pub(crate) fn check(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Checkbox {
    Checkbox::new(id).large().label(label.into()).checked(on)
}

/// Escolha única; quem chama desmarca as demais.
pub(crate) fn radio(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Radio {
    Radio::new(id).large().label(label.into()).checked(on)
}

/// Dica de elemento que não é botão: `.tooltip(tip(texto))` (o elemento precisa de `.id(..)`).
pub(crate) fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |window, cx| Tooltip::new(text.clone()).build(window, cx)
}

pub(crate) fn small(text: impl Into<SharedString>, color: Hsla) -> Div {
    div().text_size(u(font::SM)).text_color(color).child(text.into())
}
