//! Funções puras da interface: formatação, URLs, filtros do repositório, GameBanana e NSZ.
use crate::catalog::{norm, Catalog, ModEntry, Source};
use crate::emu::RomFile;
use crate::gamebanana::GbMod;
use crate::i18n::{Lang, K};
use regex::Regex;
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::LazyLock;

// ---------------------------------------------------------------- números e datas

fn dec(lang: Lang) -> char {
    match lang {
        Lang::Pt => ',',
        Lang::En => '.',
    }
}

/// Inteiro com separador de milhar do idioma (`1.234` / `1,234`).
pub fn thousands(n: u64, lang: Lang) -> String {
    let s = n.to_string();
    let sep = match lang {
        Lang::Pt => '.',
        Lang::En => ',',
    };
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(sep);
        }
        out.push(ch);
    }
    out
}

const GIB: u64 = 1 << 30;
const MIB: u64 = 1 << 20;
const KIB: u64 = 1 << 10;

/// Tamanho como o Svelte: `1,5 GB` / `4 MB` / `512 KB`.
pub fn fmt_size(n: u64, lang: Lang) -> String {
    if n >= GIB {
        let tenths = ((n as u128 * 10 + GIB as u128 / 2) / GIB as u128) as u64;
        format!("{}{}{} GB", thousands(tenths / 10, lang), dec(lang), tenths % 10)
    } else if n >= MIB {
        format!("{} MB", thousands((n + MIB / 2) / MIB, lang))
    } else {
        format!("{} KB", thousands(((n + KIB / 2) / KIB).max(1), lang))
    }
}

/// Contagem compacta como `toLocaleString(..., { notation: "compact", maximumFractionDigits: 1 })`:
/// `1.2K`/`1.2M` em inglês, `1,2 mil`/`1,2 mi` em português. 999.950 vira `1M`/`1 mi`.
pub fn compact(n: u64, lang: Lang) -> String {
    if n < 1000 {
        return n.to_string();
    }
    let units: [(u64, &str, &str); 3] = [
        (1_000, "K", " mil"),
        (1_000_000, "M", " mi"),
        (1_000_000_000, "B", " bi"),
    ];
    let mut i = 0;
    while i + 1 < units.len() {
        let unit = units[i].0 as u128;
        // arredondar para 1 decimal pode atingir a unidade seguinte (999.950 -> 1M)
        if (n as u128 * 10 + unit / 2) / unit >= 10_000 {
            i += 1;
        } else {
            break;
        }
    }
    let unit = units[i].0 as u128;
    let tenths = ((n as u128 * 10 + unit / 2) / unit) as u64;
    let suffix = match lang {
        Lang::Pt => units[i].2,
        Lang::En => units[i].1,
    };
    let whole = thousands(tenths / 10, lang);
    if tenths % 10 == 0 {
        format!("{whole}{suffix}")
    } else {
        format!("{whole}{}{}{suffix}", dec(lang), tenths % 10)
    }
}

/// Data (segundos Unix) no fuso local: `25/12/2026` em português, `12/25/2026` em inglês.
pub fn date(secs: i64, lang: Lang) -> String {
    let Ok(ts) = jiff::Timestamp::from_second(secs) else {
        return String::new();
    };
    let z = ts.to_zoned_datetime(jiff::tz::TimeZone::system());
    match lang {
        Lang::Pt => format!("{:02}/{:02}/{}", z.day(), z.month(), z.year()),
        Lang::En => format!("{}/{}/{}", z.month(), z.day(), z.year()),
    }
}

/// `M:SS` para o cronômetro da aba NSZ.
pub fn fmt_duration(ms: u64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Iniciais (até 2) para jogos sem capa; `?` se não houver letra ou número.
pub fn initials(s: &str) -> String {
    let out: String = s
        .split_whitespace()
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .collect::<String>()
        .to_uppercase();
    if out.is_empty() {
        "?".into()
    } else {
        out
    }
}

// ---------------------------------------------------------------- links

/// Caminho do mod na fonte, sem o prefixo `<fonte>:`.
pub fn mod_path(m: &ModEntry) -> &str {
    let id = m.id.as_str();
    if m.source == Source::Official {
        id
    } else {
        id.strip_prefix(m.source.id_prefix()).unwrap_or(id)
    }
}

/// URL do botão "Ver no GitHub" (ou no GameBanana).
pub fn github_url(m: &ModEntry) -> String {
    let path = mod_path(m);
    match m.source {
        Source::Gamebanana => format!("https://gamebanana.com/mods/{path}"),
        Source::Ptbr => format!(
            "https://github.com/{}/releases/tag/{}",
            m.source.repo(),
            m.source.branch()
        ),
        s => format!(
            "https://github.com/{}/tree/{}/{}",
            s.repo(),
            s.branch(),
            crate::install::encode_path(path)
        ),
    }
}

// ---------------------------------------------------------------- repositório

/// Filtros da lista de mods do repositório (`+page.svelte:303-330`).
#[derive(Clone, Debug, Default)]
pub struct RepoFilter {
    pub search: String,
    /// `None` = todas as fontes.
    pub source: Option<Source>,
    pub only_match: bool,
    pub game_version: Option<String>,
}

/// Mod passa pelos filtros de fonte, versão e busca (`pass` do Svelte).
pub fn pass(m: &ModEntry, f: &RepoFilter, match_only: bool) -> bool {
    if let Some(src) = f.source {
        if m.source != src {
            return false;
        }
    }
    if match_only && f.only_match {
        if let (Some(gv), Some(mv)) = (&f.game_version, &m.version) {
            if gv != mv {
                return false;
            }
        }
    }
    let q = f.search.trim().to_lowercase();
    q.is_empty() || m.name.to_lowercase().contains(&q) || m.id.to_lowercase().contains(&q)
}

/// Mods feitos para o jogo (`tid` igual ao do jogo).
pub fn available<'a>(catalog: &'a Catalog, tid: &str, f: &RepoFilter) -> Vec<&'a ModEntry> {
    catalog
        .mods
        .iter()
        .filter(|m| m.tid.as_deref() == Some(tid) && pass(m, f, true))
        .collect()
}

/// Mods sem TID cujo nome de grupo bate (normalizado) com o nome do jogo.
pub fn possible<'a>(catalog: &'a Catalog, game_name: &str, f: &RepoFilter) -> Vec<&'a ModEntry> {
    let g = norm(game_name);
    if g.is_empty() {
        return Vec::new();
    }
    catalog
        .mods
        .iter()
        .filter(|m| {
            if m.tid.is_some() || !pass(m, f, true) {
                return false;
            }
            let k = norm(&m.group);
            !k.is_empty() && (k.contains(&g) || g.contains(&k))
        })
        .collect()
}

/// Quantos resultados da busca geral a tela desenha.
pub const SEARCH_MAX: usize = 200;

/// Demais mods do catálogo que passam nos filtros (ignoram `only_match`), fora de disponíveis/possíveis.
pub fn search_hits<'a>(
    catalog: &'a Catalog,
    available: &[&ModEntry],
    possible: &[&ModEntry],
    f: &RepoFilter,
) -> Vec<&'a ModEntry> {
    if f.search.trim().is_empty() {
        return Vec::new();
    }
    let listed: HashSet<&str> = available.iter().chain(possible.iter()).map(|m| m.id.as_str()).collect();
    catalog
        .mods
        .iter()
        .filter(|m| !listed.contains(m.id.as_str()) && pass(m, f, false))
        .collect()
}

pub fn search_results<'a, 'b>(hits: &'b [&'a ModEntry]) -> &'b [&'a ModEntry] {
    &hits[..hits.len().min(SEARCH_MAX)]
}

// ---------------------------------------------------------------- GameBanana

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Likes,
    Newest,
    Views,
    Downloads,
    Name,
}

/// Filtros da lista do GameBanana (`+page.svelte:330-392`).
#[derive(Clone, Debug)]
pub struct GbFilter {
    pub search: String,
    /// `"all"` = todas as categorias.
    pub category: String,
    pub featured: bool,
    pub hide_nsfw: bool,
    pub sort: Sort,
}

impl Default for GbFilter {
    fn default() -> Self {
        Self {
            search: String::new(),
            category: "all".into(),
            featured: false,
            hide_nsfw: true,
            sort: Sort::Likes,
        }
    }
}

/// Id numérico do mod no GameBanana (`files[0].src`).
pub fn mod_row_id(m: &GbMod) -> &str {
    m.entry.files.first().map(|f| f.src.as_str()).unwrap_or("")
}

/// Índices em `mods` que passam nos filtros, na ordem escolhida.
pub fn visible(mods: &[GbMod], f: &GbFilter, ranks: &HashMap<String, usize>) -> Vec<usize> {
    let query = f.search.trim().to_lowercase();
    let terms: Vec<&str> = query.split_whitespace().collect();
    let cat = f.category.to_lowercase();
    let mut out: Vec<usize> = mods
        .iter()
        .enumerate()
        .filter(|(_, m)| {
            if f.featured && !m.featured {
                return false;
            }
            if f.hide_nsfw && m.nsfw {
                return false;
            }
            if cat != "all" && !m.category.as_deref().is_some_and(|c| c.to_lowercase() == cat) {
                return false;
            }
            if terms.is_empty() {
                return true;
            }
            let name = m.entry.name.to_lowercase();
            let id = m.entry.id.to_lowercase();
            terms.iter().all(|t| name.contains(t) || id.contains(t))
        })
        .map(|(i, _)| i)
        .collect();

    let cmp = |a: usize, b: usize| -> Ordering {
        let (ma, mb) = (&mods[a], &mods[b]);
        match f.sort {
            Sort::Likes => mb
                .likes
                .cmp(&ma.likes)
                .then_with(|| ma.entry.name.to_lowercase().cmp(&mb.entry.name.to_lowercase())),
            Sort::Views => mb.views.cmp(&ma.views).then_with(|| mb.likes.cmp(&ma.likes)),
            Sort::Downloads => {
                let rank = |m: &GbMod| ranks.get(mod_row_id(m)).copied().unwrap_or(usize::MAX);
                rank(ma).cmp(&rank(mb)).then_with(|| mb.likes.cmp(&ma.likes))
            }
            Sort::Newest => {
                let idn = |m: &GbMod| mod_row_id(m).parse::<u64>().unwrap_or(0);
                idn(mb).cmp(&idn(ma))
            }
            Sort::Name => ma.entry.name.to_lowercase().cmp(&mb.entry.name.to_lowercase()),
        }
    };
    out.sort_by(|a, b| cmp(*a, *b));
    out
}

/// Categorias de todos os mods do jogo (nomes em ordem) e contagem sob os filtros atuais.
pub fn category_counts(mods: &[GbMod], f: &GbFilter) -> (Vec<String>, HashMap<String, usize>) {
    let mut names = BTreeSet::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    counts.insert("all".into(), 0);
    for m in mods {
        if let Some(c) = &m.category {
            names.insert(c.clone());
        }
        if f.hide_nsfw && m.nsfw {
            continue;
        }
        if f.featured && !m.featured {
            continue;
        }
        *counts.entry("all".into()).or_default() += 1;
        if let Some(c) = &m.category {
            *counts.entry(c.clone()).or_default() += 1;
        }
    }
    (names.into_iter().collect(), counts)
}

fn strip_block(s: &str, tag: &str) -> String {
    let lower = s.to_ascii_lowercase();
    let open = format!("<{tag}");
    let close = format!("</{tag}");
    let mut out = String::new();
    let mut i = 0;
    while let Some(a) = lower[i..].find(&open) {
        let a = i + a;
        out.push_str(&s[i..a]);
        match lower[a..].find(&close).and_then(|b| lower[a + b..].find('>').map(|c| a + b + c + 1)) {
            Some(next) => i = next,
            None => {
                i = s.len();
                break;
            }
        }
    }
    if i <= s.len() {
        out.push_str(&s[i..]);
    }
    out
}

/// Descrição do GameBanana vem em HTML de terceiros: só texto, sem markup (`+page.svelte:682-686`).
pub fn plain(html: &str) -> String {
    let mut s = strip_block(&strip_block(html, "script"), "style");
    for tag in [
        "<br>", "<br/>", "<br />", "<BR>", "<BR/>", "<BR />", "</p>", "</P>", "</li>", "</LI>",
    ] {
        s = s.replace(tag, "\n");
    }
    let mut out = String::new();
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    let out = out
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#039;", "'");
    let mut res = String::with_capacity(out.len());
    let mut nl = 0;
    for ch in out.chars() {
        if ch == '\n' {
            nl += 1;
            if nl > 2 {
                continue;
            }
        } else {
            nl = 0;
        }
        res.push(ch);
    }
    res.trim().to_string()
}

// ---------------------------------------------------------------- NSZ

static CLEAN_TAG_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\s*\[(?:[0-9a-f]{16}|v\d+)\]").unwrap());
static CLEAN_SIZE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\([\d.]+ GB\)").unwrap());
static CLEAN_EXT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.[^.]+$").unwrap());

/// Nome sem `[TID]`/`[v1]`, sem `(12.3 GB)` e sem extensão; cai no original se esvaziar.
pub fn clean_name(n: &str) -> String {
    let s = CLEAN_TAG_RE.replace_all(n, "");
    let s = CLEAN_SIZE_RE.replace(&s, "");
    let s = CLEAN_EXT_RE.replace(&s, "");
    if s.is_empty() {
        n.to_string()
    } else {
        s.into_owned()
    }
}

/// Papel do arquivo no grupo; o TID de jogo base termina em 000, update em 800, DLC no resto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RomKind {
    Base,
    Update,
    Dlc,
}

impl RomKind {
    pub fn key(self) -> K {
        match self {
            RomKind::Base => K::TagBase,
            RomKind::Update => K::TagUpdate,
            RomKind::Dlc => K::TagDlc,
        }
    }
}

static ROM_TID_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b[0-9a-f]{13}([0-9a-f]{3})\b").unwrap());

pub fn kind_of(n: &str) -> Option<RomKind> {
    if n.to_lowercase().contains("dlc") {
        return Some(RomKind::Dlc);
    }
    let tid = ROM_TID_RE.captures(n)?.get(1)?.as_str().to_lowercase();
    match tid.as_str() {
        "000" => Some(RomKind::Base),
        "800" => Some(RomKind::Update),
        _ => Some(RomKind::Dlc),
    }
}

static BASE_TID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b[0-9a-f]{16}\b").unwrap());

/// Chave do grupo: TID com os 13 bits baixos zerados (updates e DLCs caem no jogo); senão o nome limpo.
pub fn base_key(n: &str) -> String {
    match BASE_TID_RE.find_iter(n).last() {
        Some(m) => {
            let tid = u64::from_str_radix(m.as_str(), 16).unwrap_or(0);
            format!("{:016x}", tid & !0x1fff)
        }
        None => clean_name(n),
    }
}

static ITEM_TRIM_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\s\-\[\]]+|[\s\]]+$").unwrap());

/// Nome do arquivo sem o nome do jogo no início (`itemName` do Svelte).
pub fn item_name(file_name: &str, game: &str) -> String {
    let n = clean_name(file_name);
    if n.starts_with(game) {
        let rest = ITEM_TRIM_RE.replace_all(&n[game.len()..], "");
        if rest.is_empty() {
            n
        } else {
            rest.into_owned()
        }
    } else {
        n
    }
}

/// Grupo de arquivos ROM do mesmo jogo (base, updates e DLCs juntos).
#[derive(Clone, Debug)]
pub struct RomGroup<'a> {
    pub key: String,
    pub name: String,
    pub size: u64,
    pub items: Vec<&'a RomFile>,
}

/// Lista exibida na aba NSZ: arquivos escolhidos à mão primeiro, depois os das pastas do emulador.
pub fn rom_list<'a>(picked: &'a [RomFile], roms: &'a [RomFile]) -> Vec<&'a RomFile> {
    let mut out: Vec<&RomFile> = picked.iter().collect();
    out.extend(roms.iter().filter(|r| !picked.iter().any(|p| p.path == r.path)));
    out
}

/// Filtra a lista exibida pelo trecho do caminho.
pub fn filter_roms<'a>(list: &[&'a RomFile], filter: &str) -> Vec<&'a RomFile> {
    let q = filter.trim().to_lowercase();
    if q.is_empty() {
        return list.to_vec();
    }
    list.iter()
        .copied()
        .filter(|r| r.path.to_lowercase().contains(&q))
        .collect()
}

/// Agrupa por `base_key`; o nome do grupo vem do arquivo base (ou do primeiro) sem extensão.
pub fn rom_groups<'a, I>(files: I) -> Vec<RomGroup<'a>>
where
    I: IntoIterator<Item = &'a RomFile>,
{
    let mut order = Vec::new();
    let mut map: HashMap<String, Vec<&'a RomFile>> = HashMap::new();
    for r in files {
        let k = base_key(&r.name);
        if !map.contains_key(&k) {
            order.push(k.clone());
        }
        map.entry(k).or_default().push(r);
    }
    let mut groups: Vec<RomGroup> = order
        .into_iter()
        .map(|key| {
            let items = map.remove(&key).unwrap();
            let base = items
                .iter()
                .find(|r| kind_of(&r.name) == Some(RomKind::Base))
                .copied()
                .unwrap_or(items[0]);
            let short = base.name.split(" [").next().unwrap_or("").to_string();
            let name = CLEAN_EXT_RE.replace(&short, "").into_owned();
            let size = items.iter().map(|r| r.size).sum();
            RomGroup { key, name, size, items }
        })
        .collect();
    groups.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.name.cmp(&b.name))
    });
    groups
}

// ---------------------------------------------------------------- testes

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{ModFile, ModKind};
    use crate::emu::RomFile;

    #[test]
    fn compact_both_languages() {
        assert_eq!(compact(999, Lang::En), "999");
        assert_eq!(compact(999, Lang::Pt), "999");
        assert_eq!(compact(1000, Lang::En), "1K");
        assert_eq!(compact(1000, Lang::Pt), "1 mil");
        assert_eq!(compact(999_950, Lang::En), "1M");
        assert_eq!(compact(999_950, Lang::Pt), "1 mi");
        assert_eq!(compact(1_200_000, Lang::En), "1.2M");
        assert_eq!(compact(1_200_000, Lang::Pt), "1,2 mi");
        assert_eq!(compact(4168, Lang::En), "4.2K");
        assert_eq!(compact(4168, Lang::Pt), "4,2 mil");
        assert_eq!(compact(12_000, Lang::En), "12K");
        assert_eq!(compact(150_000, Lang::En), "150K");
    }

    #[test]
    fn fmt_size_units_and_language() {
        assert_eq!(fmt_size(500, Lang::Pt), "1 KB");
        assert_eq!(fmt_size(1536 * 1024, Lang::Pt), "2 MB");
        assert_eq!(fmt_size(1536 * 1024 * 1024, Lang::Pt), "1,5 GB");
        assert_eq!(fmt_size(1536 * 1024 * 1024, Lang::En), "1.5 GB");
        assert_eq!(fmt_size(3 * GIB + GIB / 2, Lang::Pt), "3,5 GB");
    }

    #[test]
    fn thousands_separator() {
        assert_eq!(thousands(0, Lang::Pt), "0");
        assert_eq!(thousands(999, Lang::Pt), "999");
        assert_eq!(thousands(1000, Lang::Pt), "1.000");
        assert_eq!(thousands(1_234_567, Lang::En), "1,234,567");
    }

    #[test]
    fn duration_and_initials() {
        assert_eq!(fmt_duration(0), "0:00");
        assert_eq!(fmt_duration(61_000), "1:01");
        assert_eq!(fmt_duration(3_600_000), "60:00");
        assert_eq!(initials("Super Smash Bros. Ultimate"), "SS");
        assert_eq!(initials("  the legend of zelda"), "TL");
        assert_eq!(initials("---"), "?");
    }

    #[test]
    fn kind_of_tid_kinds_and_no_tid() {
        assert_eq!(kind_of("Game [01006A800016E000].nsp"), Some(RomKind::Base));
        assert_eq!(kind_of("Game [01006A800016E800].nsp"), Some(RomKind::Update));
        assert_eq!(kind_of("Game [01006A800016F001].nsp"), Some(RomKind::Dlc));
        assert_eq!(kind_of("Game [01006A800016F001].nsz"), Some(RomKind::Dlc));
        assert_eq!(kind_of("Game DLC pack.nsp"), Some(RomKind::Dlc));
        assert_eq!(kind_of("Game.nsp"), None);
        assert_eq!(kind_of("Game [v1.0].nsp"), None);
    }

    #[test]
    fn base_key_merges_update_and_dlc_into_game() {
        let base = base_key("Game [01006A800016E000].nsp");
        assert_eq!(base, "01006a800016e000");
        assert_eq!(base_key("Game [01006A800016E800].nsp"), base);
        assert_eq!(base_key("Game [01006A800016F001].nsp"), base);
        assert_eq!(base_key("Game [01006A800016E800].nsz"), base);
        assert_eq!(base_key("Other Mod [v2].nsp"), "Other Mod");
    }

    #[test]
    fn clean_name_and_item_name() {
        assert_eq!(clean_name("Mario Kart [0100152000022000].nsp"), "Mario Kart");
        assert_eq!(clean_name("Game [v1] (12.3 GB).xci"), "Game");
        assert_eq!(clean_name("Plain.nsp"), "Plain");
        assert_eq!(clean_name(".nsp"), ".nsp");
        assert_eq!(item_name("Game Update [01006A800016E800].nsp", "Game Update"), "Game Update");
        assert_eq!(item_name("Game - DLC [v1].nsp", "Game"), "DLC");
        assert_eq!(item_name("Other Name.nsp", "Game"), "Other Name");
    }

    #[test]
    fn groups_merge_and_sort() {
        let rom = |path: &str, name: &str, size: u64| RomFile {
            path: path.into(),
            name: name.into(),
            ext: "nsp".into(),
            size,
        };
        let roms = vec![
            rom("b.nsp", "Zelda [01006A800016E800].nsp", 10),
            rom("a.nsp", "Zelda [01006A800016E000].nsp", 20),
            rom("c.nsp", "Alpha.nsp", 5),
        ];
        let refs: Vec<&RomFile> = roms.iter().collect();
        let gs = rom_groups(refs);
        assert_eq!(gs.len(), 2);
        assert_eq!(gs[0].name, "Alpha");
        assert_eq!(gs[1].name, "Zelda");
        assert_eq!(gs[1].items.len(), 2);
        assert_eq!(gs[1].size, 30);
        let picked = [rom_dup(&roms[0])];
        let list = rom_list(&picked, &roms);
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].path, "b.nsp");
        let shown = filter_roms(&list, "C.NSP");
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].name, "Alpha.nsp");
    }

    fn rom_dup(r: &RomFile) -> RomFile {
        RomFile {
            path: r.path.clone(),
            name: r.name.clone(),
            ext: r.ext.clone(),
            size: r.size,
        }
    }

    fn gb(id: u64, name: &str, likes: u32, views: u32, featured: bool, nsfw: bool, cat: Option<&str>) -> GbMod {
        GbMod {
            entry: ModEntry {
                id: format!("gamebanana:{id}"),
                tid: Some("01006A800016E000".into()),
                name: name.into(),
                version: None,
                kind: ModKind::Archive,
                files: vec![ModFile {
                    src: id.to_string(),
                    dest: String::new(),
                }],
                size: 0,
                group: String::new(),
                source: Source::Gamebanana,
            },
            thumb: None,
            likes,
            views,
            featured,
            nsfw,
            category: cat.map(str::to_string),
        }
    }

    fn sample() -> Vec<GbMod> {
        vec![
            gb(100, "Alpha Mod", 10, 500, false, false, Some("Skins")),
            gb(300, "Beta Mod", 90, 100, true, false, Some("Effects")),
            gb(200, "Gamma NSFW", 500, 9000, false, true, Some("Skins")),
            gb(400, "Delta Mod", 50, 700, false, false, None),
        ]
    }

    fn names(mods: &[GbMod], f: &GbFilter, ranks: &HashMap<String, usize>) -> Vec<String> {
        visible(mods, f, ranks)
            .into_iter()
            .map(|i| mods[i].entry.name.clone())
            .collect()
    }

    #[test]
    fn nsfw_filter_hides_by_default_and_shows_when_off() {
        let mods = sample();
        let f = GbFilter::default();
        let names_on = names(&mods, &f, &HashMap::new());
        assert!(!names_on.iter().any(|n| n.contains("NSFW")));
        let f = GbFilter {
            hide_nsfw: false,
            ..GbFilter::default()
        };
        let names_off = names(&mods, &f, &HashMap::new());
        assert!(names_off.contains(&"Gamma NSFW".to_string()));
    }

    #[test]
    fn category_and_featured_filters() {
        let mods = sample();
        let f = GbFilter {
            category: "Skins".into(),
            ..GbFilter::default()
        };
        assert_eq!(names(&mods, &f, &HashMap::new()), vec!["Alpha Mod"]);
        let f = GbFilter {
            featured: true,
            ..GbFilter::default()
        };
        assert_eq!(names(&mods, &f, &HashMap::new()), vec!["Beta Mod"]);
    }

    #[test]
    fn search_terms_match_name_and_id() {
        let mods = sample();
        let f = GbFilter {
            search: "delta".into(),
            ..GbFilter::default()
        };
        assert_eq!(names(&mods, &f, &HashMap::new()), vec!["Delta Mod"]);
        let f = GbFilter {
            search: "100".into(),
            ..GbFilter::default()
        };
        assert_eq!(names(&mods, &f, &HashMap::new()), vec!["Alpha Mod"]);
        let f = GbFilter {
            search: "mod alpha".into(),
            ..GbFilter::default()
        };
        assert_eq!(names(&mods, &f, &HashMap::new()), vec!["Alpha Mod"]);
    }

    #[test]
    fn names_sort_ignoring_case() {
        let mods = vec![
            gb(1, "Zelda", 5, 0, false, false, None),
            gb(2, "apple", 5, 0, false, false, None),
            gb(3, "Mario", 5, 0, false, false, None),
        ];
        for sort in [Sort::Name, Sort::Likes] {
            let f = GbFilter { sort, ..GbFilter::default() };
            assert_eq!(names(&mods, &f, &HashMap::new()), vec!["apple", "Mario", "Zelda"]);
        }
    }

    #[test]
    fn all_five_sorts() {
        let mods = sample();
        let ranks: HashMap<String, usize> = [("400".to_string(), 0), ("100".to_string(), 1)].into_iter().collect();
        let base = || GbFilter::default();
        let by = |sort: Sort| names(&mods, &GbFilter { sort, ..base() }, &ranks);
        assert_eq!(by(Sort::Likes), vec!["Beta Mod", "Delta Mod", "Alpha Mod"]);
        assert_eq!(by(Sort::Newest), vec!["Delta Mod", "Beta Mod", "Alpha Mod"]);
        assert_eq!(by(Sort::Views), vec!["Delta Mod", "Alpha Mod", "Beta Mod"]);
        assert_eq!(by(Sort::Downloads), vec!["Delta Mod", "Alpha Mod", "Beta Mod"]);
        assert_eq!(by(Sort::Name), vec!["Alpha Mod", "Beta Mod", "Delta Mod"]);
    }

    #[test]
    fn category_counts_list_all_and_count_filtered() {
        let mut mods = sample();
        mods.push(gb(500, "Hidden NSFW Cat", 1, 1, false, true, Some("Other")));
        let f = GbFilter::default();
        let (cats, counts) = category_counts(&mods, &f);
        assert_eq!(cats, vec!["Effects".to_string(), "Other".to_string(), "Skins".to_string()]);
        assert_eq!(counts.get("all"), Some(&3));
        assert_eq!(counts.get("Skins"), Some(&1));
        assert_eq!(counts.get("Effects"), Some(&1));
        assert_eq!(counts.get("Other"), None);
        // filtro por categoria não esconde as outras categorias da lista
        let f = GbFilter {
            category: "effects".into(),
            ..GbFilter::default()
        };
        let (_, counts) = category_counts(&mods, &f);
        assert_eq!(counts.get("all"), Some(&3));
    }

    #[test]
    fn plain_strips_third_party_html() {
        let html = "<p>Hello <b>world</b><br/>Second &amp; <i>third</i></p><p>Fourth &quot;q&quot; &#39;s&#39;</p>";
        assert_eq!(plain(html), "Hello world\nSecond & third\nFourth \"q\" 's'");
        assert!(!plain("<script>alert(1)</script><p>ok</p>").contains("alert"));
    }

    fn entry(id: &str, source: Source, tid: Option<&str>, name: &str, version: Option<&str>, group: &str) -> ModEntry {
        ModEntry {
            id: id.into(),
            tid: tid.map(str::to_string),
            name: name.into(),
            version: version.map(str::to_string),
            kind: ModKind::Archive,
            files: Vec::new(),
            size: 0,
            group: group.into(),
            source,
        }
    }

    #[test]
    fn repo_filters_and_search() {
        let catalog = Catalog {
            tree_sha: String::new(),
            fetched_at: 0,
            mods: vec![
                entry("official/a", Source::Official, Some("01006A800016E000"), "Smash Alpha", Some("1.0"), ""),
                entry("wiki:b", Source::Wiki, Some("01006A800016E000"), "Smash Beta", Some("2.0"), ""),
                entry("wiki:c", Source::Wiki, Some("01006A800016E000"), "Smash Gamma", None, ""),
                entry("official/d", Source::Official, None, "Other", None, "Smash Ultimate - 1"),
                entry("official/e", Source::Official, Some("0100152000022000"), "Smash Alpha elsewhere", None, ""),
            ],
            names: HashMap::new(),
            schema: 0,
        };
        let f = RepoFilter::default();
        let av = available(&catalog, "01006A800016E000", &f);
        assert_eq!(av.len(), 3);
        let p = possible(&catalog, "Smash Ultimate", &f);
        assert_eq!(p.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["official/d"]);

        let f = RepoFilter {
            source: Some(Source::Wiki),
            ..RepoFilter::default()
        };
        assert_eq!(available(&catalog, "01006A800016E000", &f).len(), 2);
        let f = RepoFilter {
            only_match: true,
            game_version: Some("2.0".into()),
            ..RepoFilter::default()
        };
        let av = available(&catalog, "01006A800016E000", &f);
        assert_eq!(av.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["wiki:b", "wiki:c"]);

        let f = RepoFilter {
            search: "alpha".into(),
            ..RepoFilter::default()
        };
        let av = available(&catalog, "01006A800016E000", &f);
        let p = possible(&catalog, "Smash Ultimate", &f);
        let hits = search_hits(&catalog, &av, &p, &f);
        assert_eq!(hits.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(), vec!["official/e"]);
        assert_eq!(search_results(&hits).len(), 1);
    }

    #[test]
    fn github_urls_by_source() {
        let m = entry("dir/my mod.nsp", Source::Official, None, "x", None, "");
        assert_eq!(github_url(&m), "https://github.com/ADEMOLA200/Switch-Emulator-Mod-Database/tree/develop/dir/my%20mod.nsp");
        let m = entry("theboy181:dir/x.txt", Source::Theboy181, None, "x", None, "");
        assert_eq!(github_url(&m), "https://github.com/theboy181/switch-ptchtxt-mods/tree/main/dir/x.txt");
        let m = entry("ptbr:anything", Source::Ptbr, None, "x", None, "");
        assert_eq!(github_url(&m), "https://github.com/staticpiratex/Traducoes-SWITCH-PTBR/releases/tag/NintendoSwitch");
        let m = entry("gamebanana:12345", Source::Gamebanana, None, "x", None, "");
        assert_eq!(github_url(&m), "https://gamebanana.com/mods/12345");
        assert_eq!(mod_path(&m), "12345");
    }
}
