//! Dicionário PT/EN, formatação de mensagens e tradução de erros do backend.
use crate::emu::Kind;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Pt,
    En,
}

impl Lang {
    /// Locale BCP 47 para formatação e para o kit de UI.
    pub fn locale(self) -> &'static str {
        match self {
            Lang::Pt => "pt-BR",
            Lang::En => "en",
        }
    }
}

/// Idioma inicial pelo locale do sistema: `pt*` vira português, o resto inglês.
pub fn initial_lang() -> Lang {
    match sys_locale::get_locale() {
        Some(l) if l.to_lowercase().starts_with("pt") => Lang::Pt,
        _ => Lang::En,
    }
}

/// Nome de exibição do emulador (usado em `{emu}`).
pub fn emu_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Eden => "Eden",
        Kind::Yuzu => "yuzu",
        Kind::Ryujinx => "Ryujinx",
    }
}

/// Caminho padrão da pasta de dados/config do emulador em cada sistema.
pub fn emu_hint(kind: Kind) -> String {
    let (data, cfg) = if cfg!(target_os = "windows") {
        ("%APPDATA%\\", "%APPDATA%\\")
    } else if cfg!(target_os = "macos") {
        ("~/Library/Application Support/", "~/Library/Application Support/")
    } else {
        ("~/.local/share/", "~/.config/")
    };
    match kind {
        Kind::Eden => format!("{data}eden"),
        Kind::Yuzu => format!("{data}yuzu"),
        Kind::Ryujinx => format!("{cfg}Ryujinx"),
    }
}

macro_rules! dict {
    ($($key:ident => $pt:literal, $en:literal;)*) => {
        /// Chave de tradução. As variantes seguem a ordem do dicionário e da tabela.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum K {
            $($key),*
        }

        const PT_TABLE: &[&str] = &[$($pt),*];
        const EN_TABLE: &[&str] = &[$($en),*];

        impl K {
            #[cfg(test)]
            pub const ALL: &'static [K] = &[$(K::$key),*];

            pub fn raw(self, lang: Lang) -> &'static str {
                match lang {
                    Lang::Pt => PT_TABLE[self as usize],
                    Lang::En => EN_TABLE[self as usize],
                }
            }
        }
    };
}

dict! {
    EdenLabel => "{emu}: {path}", "{emu}: {path}";
    NotFound => "não encontrado", "not found";
    Change => "Alterar…", "Change…";
    TabMods => "Mods", "Mods";
    Games => "Jogos", "Games";
    TabNsz => "Compressão (NSZ)", "Compression (NSZ)";
    CatalogFrom => "Catálogo de {date}", "Catalog from {date}";
    RefreshCatalog => "Atualizar catálogo", "Refresh catalog";
    Refreshing => "Atualizando…", "Refreshing…";
    Language => "Idioma", "Language";
    Dismiss => "Fechar aviso", "Dismiss";
    NoEden => "Não encontrei a pasta de dados do {emu}.", "{emu}'s data folder was not found.";
    NoEdenHint => "Normalmente fica em {path}. Abra o {emu} uma vez e depois escolha essa pasta.", "It is usually {path}. Open {emu} once, then choose that folder.";
    PickEden => "Escolher pasta do {emu}…", "Choose {emu} folder…";
    EdenDirTitle => "Pasta de dados do {emu}", "{emu} data folder";
    FilterGames => "Buscar jogos", "Search games";
    NoGames => "Nenhum jogo encontrado. Abra o {emu} e adicione sua pasta de jogos.", "No games found. Open {emu} and add your games folder.";
    TidTitle => "ID do título (TID)", "Title ID (TID)";
    SelectGame => "Selecione um jogo.", "Select a game.";
    Installed => "Instalados", "Installed";
    OpenModFolder => "Abrir pasta de mods", "Open mods folder";
    Remove => "Remover", "Remove";
    ConfirmRemoveTitle => "Remover item", "Remove item";
    ConfirmRemoveDesc => "Os arquivos instalados desta pasta serão apagados permanentemente.", "The installed files in this folder will be permanently deleted.";
    ConfirmRemoveSaveDesc => "O registro do save será desassociado do gerenciador. Seus arquivos na NAND permanecerão intactos.", "The save entry will be detached from the manager. Your files on NAND will remain intact.";
    NoInstalled => "Nenhum mod instalado pelo Eden Mod Manager.", "No mods installed by Eden Mod Manager.";
    AddLocal => "Instalar de arquivo", "Install from file";
    ModArchive => "Mod (zip, 7z, rar)", "Mod (zip, 7z, rar)";
    UpdateAvailable => "Arquivo mais recente disponível", "Newer file available";
    UpdateCount => "{n} mod(s) com arquivo mais recente", "{n} mod(s) with a newer file";
    UpdateMod => "Atualizar", "Update";
    UpdateAll => "Atualizar todos", "Update all";
    UpdatedMods => "Mods atualizados: {n}.", "Mods updated: {n}.";
    UpdatedChoose => "Falta escolher a variante: {n}. Use Atualizar em cada mod.", "Variant still to choose: {n}. Use Update on each mod.";
    UpdatedFailed => "Falhas: {n}.", "Failures: {n}.";
    ChooseUpdateTitle => "Escolha a variante que substitui a instalada", "Choose the variant that replaces the installed one";
    ChooseUpdateHint => "O pacote mudou e tem mais de uma opção.", "The package changed and has more than one option.";
    Enable => "Ativar", "Enable";
    Disable => "Desativar", "Disable";
    ToggleHint => "Grava na configuração do emulador. Faça com o emulador fechado: ele sobrescreve a configuração ao sair.", "Written to the emulator config. Do it with the emulator closed: it overwrites its config on exit.";
    Conflict => "{folders}: {n} arquivo(s) em comum", "{folders}: {n} file(s) in common";
    Available => "Disponíveis", "Available";
    NoAvailable => "Nenhum mod feito para este jogo (mesmo ID do título).", "No mods made for this game (same title ID).";
    Possible => "Possíveis correspondências", "Possible matches";
    SearchAll => "Buscar em todo o catálogo", "Search the whole catalog";
    FilterMods => "Buscar mods", "Search mods";
    SrcAll => "Todas as fontes", "All sources";
    ViewLabel => "Origem dos mods", "Mod origin";
    ViewRepo => "Repositório", "Repository";
    GbWarnTitle => "Conteúdo de terceiros.", "Third-party content.";
    GbWarn => "Estes mods não fazem parte do repositório do Eden Mod Manager: são enviados por usuários e hospedados no GameBanana. O app apenas baixa o arquivo de lá e o instala, sem revisar o conteúdo. Instale só de autores em quem você confia.", "These mods are not part of the Eden Mod Manager repository: they are uploaded by users and hosted on GameBanana. The app only downloads the file from there and installs it, without reviewing it. Only install from authors you trust.";
    GbWarnShort => "Mod de terceiros hospedado no GameBanana, sem revisão.", "Third-party mod hosted on GameBanana, not reviewed.";
    NszCompressedTitle => "Jogo compactado (NSZ / XCZ)", "Compressed game (NSZ / XCZ)";
    NszCompressedDesc => "Emuladores não iniciam jogos compactados diretamente. Descomprima para .nsp/.xci para jogar.", "Emulators cannot launch compressed games directly. Decompress to .nsp/.xci to play.";
    DecompressInNsz => "Descomprimir na aba NSZ", "Decompress in NSZ tab";
    UpdatePackageFound => "Pacote de update registrado no emulador", "Update package registered in emulator";
    UpdatePackageUnregistered => "Pacote de update encontrado (não registrado no emulador)", "Update package found (not registered in emulator)";
    UpdatePackageUnregisteredTip => "O arquivo de update foi localizado, mas não pôde ser gravado na configuração do emulador.", "The update file was located, but could not be written to the emulator configuration.";
    Dependencies => "Dependências externas", "External dependencies";
    DependenciesNotice => "Alguns mods de Super Smash Bros. Ultimate exigem Skyline + ARCropolis. O app instala os dois automaticamente.", "Some Super Smash Bros. Ultimate mods require Skyline + ARCropolis. The app installs both automatically.";
    DependenciesIntro => "Mods de Smash que usam ARCropolis precisam dos dois na SD emulada. O app baixa as versões mais recentes do GitHub e não substitui arquivos existentes.", "Smash mods that use ARCropolis need both on the emulated SD card. The app downloads the latest versions from GitHub and doesn't overwrite existing files.";
    DependenciesYuzu => "yuzu não é compatível com ARCropolis. Use Eden para seguir este guia.", "yuzu does not support ARCropolis. Use Eden to follow this guide.";
    DependenciesRyujinx => "O suporte a Skyline e ARCropolis no Ryujinx é limitado. Confira a compatibilidade das versões e do mod; estes passos não garantem que ele funcione.", "Skyline and ARCropolis support on Ryujinx is limited. Check the versions and the mod for compatibility; these steps do not guarantee that it will work.";
    DependenciesStep1 => "Instale os frameworks", "Install the frameworks";
    DependenciesAuto => "Feche o jogo e o emulador antes. O app também instala o que faltar quando você instala ou ativa um mod ARCropolis.", "Close the game and the emulator first. The app also installs whatever is missing when you install or enable an ARCropolis mod.";
    DependenciesInstallNow => "Instalar Skyline + ARCropolis", "Install Skyline + ARCropolis";
    DependenciesReady => "Skyline e ARCropolis estão instalados na SD emulada.", "Skyline and ARCropolis are installed on the emulated SD card.";
    DependenciesMissing => "Ainda não instalado: {list}. O app instala automaticamente ao instalar ou ativar um mod ARCropolis.", "Not installed yet: {list}. The app installs it automatically when you install or enable an ARCropolis mod.";
    SkylineMissing => "Ainda não instalado: {list}. Os mods deste jogo usam plugins do Skyline; o app instala automaticamente ao instalá-los ou ativá-los.", "Not installed yet: {list}. This game's mods use Skyline plugins; the app installs it automatically when you install or enable them.";
    SkylineReady => "O Skyline está instalado para este jogo.", "Skyline is installed for this game.";
    SkylineInstallNow => "Instalar Skyline", "Install Skyline";
    DependenciesStep3 => "Confirme o carregamento", "Check that the loader is running";
    DependenciesVerify => "Abra o Smash e procure a versão do ARCropolis na tela de título. Se não aparecer, confira a compatibilidade das versões e feche o jogo.", "Open Smash and look for the ARCropolis version on the title screen. If it doesn't show up, check version compatibility and close the game.";
    DependenciesStep4 => "Instale e ative o mod", "Install and enable the mod";
    DependenciesInstall => "Instale pelo GameBanana ou de um arquivo. Na primeira detecção, pode ser preciso ativar o mod no Mod Manager dentro do jogo.", "Install from GameBanana or from a file. On first detection, you may need to enable the mod in the in-game Mod Manager.";
    DependenciesOther => "Mods de outros jogos podem exigir loaders próprios. Confira a página de cada mod; este aviso não detecta essas dependências.", "Mods for other games may need their own loaders. Check each mod's page; this notice doesn't detect those dependencies.";
    SrcOfficial => "Oficial", "Official";
    OnlyMatch => "Só compatíveis com v{v}", "Only v{v} compatible";
    Play => "Jogar", "Play";
    PickEmuExe => "Selecione o executável do {emu}", "Select the {emu} executable";
    PickGameFile => "Selecione o arquivo do jogo {name}", "Select the game file for {name}";
    Launched => "Iniciando {name}…", "Starting {name}…";
    OnlyMatchTip => "Mostrar só mods da versão {v} do jogo (mods sem versão continuam visíveis)", "Show only mods for game version {v} (mods without a version stay visible)";
    NothingMatches => "Nada com esses filtros.", "Nothing matches these filters.";
    GuideOpen => "Guia", "Guide";
    Menu => "Menu", "Menu";
    Settings => "Configurações", "Settings";
    SetAppearance => "Aparência", "Appearance";
    SetMica => "Transparência da janela (Mica)", "Window transparency (Mica)";
    SetUpdates => "Atualizações", "Updates";
    SetVersion => "Versão {v}", "Version {v}";
    SetAutoCheck => "Procurar atualizações ao abrir", "Check for updates on startup";
    GbMode => "Mods do GameBanana", "GameBanana mods";
    GbCurated => "Curados", "Curated";
    GbAll => "Todos", "All";
    GbSortLikes => "Mais curtidos", "Most liked";
    GbSortNewest => "Mais recentes", "Newest";
    GbSortViews => "Mais visualizados", "Most viewed";
    GbSortDownloads => "Mais baixados", "Most downloaded";
    GbSortName => "Nome (A-Z)", "Name (A-Z)";
    GbFeaturedOnly => "Destaques", "Featured";
    GbFeaturedOnlyTip => "Mostrar apenas mods destacados pelo GameBanana", "Show only mods featured on GameBanana";
    FilterNsfw => "Filtrar NSFW", "Filter NSFW";
    FilterNsfwTip => "Ocultar mods com conteúdo adulto (+18)", "Hide mods with adult content (18+)";
    ConfirmNsfwTitle => "Conteúdo Adulto (+18)", "Adult Content (18+)";
    ConfirmNsfwShow => "Deseja desativar o filtro e exibir mods com conteúdo adulto (+18)?", "Do you want to disable the filter and display mods with adult content (18+)?";
    ConfirmNsfwInstall => "Este mod contém conteúdo adulto (+18). Deseja continuar com a instalação?", "This mod contains adult content (18+). Do you want to proceed with installation?";
    ConfirmNsfwOk => "Exibir conteúdo", "Show content";
    NsfwModWarn => "Mod identificado como conteúdo adulto (+18).", "Mod identified as adult content (18+).";
    CatAll => "Todos os tipos", "All types";
    GbCategories => "Tipos de mods", "Mod types";
    GbLoading => "Buscando mods curados no GameBanana…", "Fetching curated GameBanana mods…";
    GbViews => "Visualizações", "Views";
    GbInstalled => "Instalado", "Installed";
    GbFailed => "Falhou", "Failed";
    GbInstalling => "Instalando…", "Installing…";
    GbBy => "por {name}", "by {name}";
    GbUpdated => "atualizado em {date}", "updated {date}";
    GbDetailLoading => "Carregando detalhes…", "Loading details…";
    GbNoText => "Sem descrição.", "No description.";
    GbLoadingAll => "Buscando todos os mods no GameBanana (pode levar um tempo)…", "Fetching all GameBanana mods (this can take a while)…";
    GbNotFound => "Este jogo não foi encontrado no GameBanana pelo nome.", "This game wasn't found on GameBanana by name.";
    GbSearchSite => "Procurar no site", "Search the site";
    GbEmptyCurated => "Nenhum mod curado (destacado ou com 50+ curtidas). Veja \"Todos\".", "No curated mods (featured or 50+ likes). Try \"All\".";
    GbEmptyAll => "Nenhum mod com arquivo para este jogo.", "No mods with files for this game.";
    ShowMore => "Mostrar mais ({n})", "Show more ({n})";
    Retry => "Tentar de novo", "Try again";
    SetFolders => "Pastas dos emuladores", "Emulator folders";
    SetCatalog => "Catálogo e ferramentas", "Catalog and tools";
    SetCache => "Cache: {size}", "Cache: {size}";
    SetClear => "Limpar cache", "Clear cache";
    SetCleared => "Cache limpo", "Cache cleared";
    SetNsz => "Ferramenta NSZ", "NSZ tool";
    SetNszNone => "Não baixada", "Not downloaded";
    SetNszRemove => "Remover (baixa de novo no próximo uso)", "Remove (downloaded again on next use)";
    SetNszRemoved => "Ferramenta NSZ removida", "NSZ tool removed";
    SetAbout => "Sobre", "About";
    SetRepo => "Repositório", "Repository";
    SetReleases => "Versões", "Releases";
    SetLegal => "Não é afiliado à Nintendo nem a nenhum emulador. Use apenas com jogos e chaves que você possui legalmente.", "Not affiliated with Nintendo or any emulator project. Use it only with games and keys you legally own.";
    SetClose => "Fechar", "Close";
    UpdCheck => "Procurar atualizações", "Check for updates";
    UpdTitle => "Versão {v} disponível", "Version {v} available";
    UpdBody => "Você está na versão {cur}. O Eden Mod Manager vai baixar a atualização e reiniciar.", "You're on version {cur}. Eden Mod Manager will download the update and restart.";
    UpdNow => "Atualizar e reiniciar", "Update and restart";
    UpdLater => "Agora não", "Not now";
    UpdLatest => "Você já está na versão mais recente ({v})", "You're on the latest version ({v})";
    Showing => "Mostrando {shown} de {total}. Refine a busca.", "Showing {shown} of {total}. Refine your search.";
    Install => "Instalar", "Install";
    ViewGithub => "Ver no GitHub", "View on GitHub";
    ViewGb => "Ver no GameBanana", "View on GameBanana";
    NFiles => "{n} arq.", "{n} files";
    VersionMatch => "Mesma versão do jogo instalado", "Matches your installed game version";
    InstalledNotice => "Instalado. Para ligar ou desligar, use a aba Instalados com o {emu} fechado.", "Installed. Turn it on or off in the Installed tab with {emu} closed.";
    ChooseTitle => "Escolha o que instalar", "Choose what to install";
    ChooseHint => "Pacotes podem ter opções conflitantes (resoluções, FPS). Marque só o necessário.", "Packages may contain conflicting options (resolutions, FPS). Check only what you need.";
    FilesCount => "({n} arquivos)", "({n} files)";
    Cancel => "Cancelar", "Cancel";
    SaveTitle => "Instalar Save Game", "Install Save Game";
    SaveWarning => "Este arquivo é um Save Game e substituirá o progresso do jogo no emulador. Um backup automático do save atual será criado antes da substituição.", "This file is a Save Game and will replace your current game progress in the emulator. An automatic backup of your existing save will be created before replacement.";
    SaveEmuClosedNotice => "Certifique-se de que o emulador está fechado antes de continuar.", "Make sure the emulator is closed before continuing.";
    SaveConfirmBtn => "Fazer Backup e Instalar Save", "Back Up and Install Save";
    SaveInstalledNotice => "Save instalado com sucesso! Um backup do save anterior foi criado.", "Save installed successfully! A backup of the previous save was created.";
    SaveBadge => "Save", "Save";
    Saves => "Saves", "Saves";
    SavesTitle => "Saves de {name}", "{name} saves";
    SavesHint => "Feche o {emu} antes de fazer backup ou restaurar. Ao restaurar, o save atual vira um novo backup.", "Close {emu} before backing up or restoring. When you restore, the current save becomes a new backup.";
    SavesNow => "Fazer backup agora", "Back up now";
    SavesRestore => "Restaurar", "Restore";
    SavesOpen => "Abrir pasta de saves", "Open save folder";
    SavesEmpty => "Nenhum backup deste jogo.", "No backups for this game.";
    SavesBackedUp => "Backup criado.", "Backup created.";
    SavesRestored => "Save restaurado. Se havia um save, ele virou um novo backup.", "Save restored. If there was a save, it became a new backup.";
    SavesMany => "{n} backups ocupam {size}. Antigos que você pode apagar: {old}.", "{n} backups use {size}. Old ones you can delete: {old}.";
    SavesPrune => "Apagar antigos…", "Delete old ones…";
    SavesPruneTitle => "Apagar backups antigos?", "Delete old backups?";
    SavesPruneDetail => "Backups que serão apagados permanentemente: {old} ({size}). Os {keep} mais recentes ficam.", "Backups to delete permanently: {old} ({size}). The {keep} most recent stay.";
    SavesPruneOk => "Apagar", "Delete";
    SavesPruned => "Backups antigos apagados.", "Old backups deleted.";
    Profiles => "Perfis de mods", "Mod profiles";
    ProfileManage => "Gerenciar perfis…", "Manage profiles…";
    ProfileHint => "Um perfil guarda quais mods estão ativos agora. Usar um nome existente substitui o perfil.", "A profile stores which mods are on right now. Using an existing name replaces that profile.";
    ProfileName => "Nome do perfil (ex.: Online, 60 FPS)", "Profile name (e.g. Online, 60 FPS)";
    ProfileSave => "Salvar mods ativos", "Save active mods";
    ProfileCount => "{n} mod(s)", "{n} mod(s)";
    ProfileEmpty => "Nenhum perfil deste jogo.", "No profiles for this game.";
    ProfileSaved => "Perfil “{name}” salvo.", "Profile “{name}” saved.";
    ProfileApplied => "Perfil “{name}” aplicado.", "Profile “{name}” applied.";
    InstallSelected => "Instalar selecionados", "Install selected";
    Emulator => "Emulador", "Emulator";
    NszIntroOther => "NSZ e XCZ são versões comprimidas de NSP e XCI. O {emu} pode não abrir esses formatos: use Descomprimir para voltar a NSP/XCI. Exige prod.keys configurado no {emu}.", "NSZ and XCZ are compressed NSP and XCI files. {emu} may not open them: use Decompress to turn them back into NSP/XCI. Requires prod.keys set up in {emu}.";
    NszIntro => "NSZ e XCZ são versões comprimidas de NSP e XCI: ocupam menos espaço e o {emu} abre do mesmo jeito. Exige prod.keys configurado no {emu}.", "NSZ and XCZ are compressed NSP and XCI files: they take less space and {emu} opens them the same way. Requires prod.keys set up in {emu}.";
    PickFile => "Escolher arquivo", "Choose file";
    SwitchGames => "Jogos Switch", "Switch games";
    DeleteOriginal => "Apagar o original ao terminar", "Delete the original when done";
    NszWhat => "O que é NSZ?", "What is NSZ?";
    TagBase => "Jogo", "Game";
    TagUpdate => "Atualização", "Update";
    TagDlc => "DLC", "DLC";
    FilterRoms => "Filtrar arquivos", "Filter files";
    RomCount => "{shown} de {total} arquivos", "{shown} of {total} files";
    QuickVerifyHint => "Usa verificação rápida antes de apagar.", "Runs a quick verification before deleting.";
    Compress => "Comprimir", "Compress";
    Decompress => "Descomprimir", "Decompress";
    Verify => "Verificar", "Verify";
    Info => "Info", "Info";
    NoRoms => "Nenhuma ROM nas pastas do {emu}.", "No ROMs in the {emu} folders.";
    VerifyOk => "Verificação OK", "Verification OK";
    InfoBelow => "Informações abaixo", "Details below";
    Done => "Concluído: {file}", "Done: {file}";
    NszFailed => "nsz falhou — veja o log abaixo", "nsz failed — see the log below";
    DownloadLabel => "Download", "Download";
    NszProgress => "Progresso do nsz", "nsz progress";
    RunCompress => "Comprimindo", "Compressing";
    RunDecompress => "Descomprimindo", "Decompressing";
    RunVerify => "Verificando", "Verifying";
    RunInfo => "Lendo informações", "Reading info";
    StageTool => "Preparando o nsz (na primeira vez ele é baixado)…", "Preparing nsz (first run downloads it)…";
    StageLegacy => "O nsz 5 não abre neste PC. Baixando uma versão compatível (~16 MB)…", "nsz 5 does not start on this PC. Downloading a compatible version (~16 MB)…";
    FailedShort => "Falhou — veja o log", "Failed — see the log";
    ObWelcomeTitle => "Bem-vindo ao Eden Mod Manager", "Welcome to Eden Mod Manager";
    ObWelcomeText => "Encontre, instale e gerencie mods de jogos de Switch no Eden, yuzu e Ryujinx.", "Find, install and manage Switch game mods for Eden, yuzu and Ryujinx.";
    ObEmuTitle => "Qual emulador você usa?", "Which emulator do you use?";
    ObEmuText => "O app procurou as pastas de dados neste computador.", "The app looked for data folders on this computer.";
    ObEmuScanning => "Procurando emuladores…", "Looking for emulators…";
    ObGames => "Jogos: {n}", "Games: {n}";
    ObReadyTitle => "Como instalar um mod", "How to install a mod";
    Ob1t => "Escolha um jogo", "Pick a game";
    Ob1b => "Os jogos do {emu} ficam na lista à esquerda. Falta algum? Abra-o uma vez no {emu}.", "Your {emu} games are in the list on the left. Missing one? Open it once in {emu}.";
    Ob2t => "Clique em Instalar", "Click Install";
    Ob2b => "Os mods vêm do repositório e do GameBanana. Troque de origem nas abas.", "Mods come from the repository and GameBanana. Switch between them with the tabs.";
    Ob3t => "Ative ou desative quando quiser", "Turn mods on or off anytime";
    Ob3b => "Com o {emu} fechado, use a chave na lista de instalados.", "With {emu} closed, use the switch in the installed list.";
    Ob3bRyu => "Com o Ryujinx fechado, use o botão na lista de instalados. Também dá para mudar no Ryujinx: botão direito no jogo → Gerenciar mods.", "With Ryujinx closed, use the button in the installed list. You can also change it in Ryujinx: right-click the game → Manage Mods.";
    Ob4t => "Comprimir jogos (opcional)", "Compress games (optional)";
    Ob4b => "A aba Comprimir reduz o tamanho dos arquivos. Não é preciso para instalar mods.", "The Compress tab makes game files smaller. You don't need it to install mods.";
    ObStep => "Etapa {n} de {total}", "Step {n} of {total}";
    ObBack => "Voltar", "Back";
    ObNext => "Continuar", "Continue";
    ObFinish => "Ir para meus jogos", "Go to my games";
    ObSkip => "Pular", "Skip";
    Home => "Início", "Home";
    HomeSub => "{games} no {emu} · {mods}", "{games} in {emu} · {mods}";
    ModsInstalled0 => "nenhum mod instalado", "no mods installed";
    ModsInstalled1 => "1 mod instalado", "1 mod installed";
    ModsInstalledN => "{n} mods instalados", "{n} mods installed";
    Games1 => "1 jogo", "1 game";
    GamesN => "{n} jogos", "{n} games";
    Mods0 => "sem mods", "no mods";
    Mods1 => "1 mod", "1 mod";
    ModsN => "{n} mods", "{n} mods";
    Updates1 => "1 atualização", "1 update";
    UpdatesN => "{n} atualizações", "{n} updates";
    Newer1 => "1 mod tem uma versão mais nova", "1 mod has a newer version";
    NewerN => "{n} mods têm uma versão mais nova", "{n} mods have a newer version";
    AvailableUpdates => "Atualizações disponíveis", "Available updates";
    YourGames => "Seus jogos", "Your games";
    NavSettings => "Ajustes", "Settings";
    PickerSub => "{games} · catálogo de {date}", "{games} · catalog from {date}";
    ProfileCurrent => "Perfil: {name}", "Profile: {name}";
    ProfileNone => "nenhum", "none";
    InstalledHint => "Desativar mantém os arquivos no lugar. Para remover um mod, abra o menu dele.", "Disabling keeps the files in place. To remove a mod, open its menu.";
    MoreActions => "Mais ações", "More actions";
    SrcLocal => "Arquivo local", "Local file";
    MadeFor => "Feito para v{v}", "Made for v{v}";
    GbWarnLine => "Conteúdo de terceiros, sem revisão. Instale só de autores em quem você confia.", "Third-party content, not reviewed. Only install from authors you trust.";
    StatViews => "visualizações", "views";
    StatLikes => "curtidas", "likes";
    StatDownloads => "downloads", "downloads";
    StatSize => "tamanho", "size";
    SavesBackups => "Backups", "Backups";
    SavesLatest => "mais recente", "latest";
    FwMissingTitle => "Falta instalar: {list}", "Missing: {list}";
    NszTitle => "Compressão NSZ", "NSZ Compression";
    NszSub => "Reduza o espaço que seus jogos ocupam. Escolha um arquivo ou use as ROMs das pastas do emulador.", "Shrink the space your games take up. Choose a file or use the ROMs found in the emulator folders.";
    DeleteOriginalSub => "Só apaga se a operação der certo", "Only deletes if the operation succeeds";
    RomsTitle => "ROMs nas pastas do emulador", "ROMs in the emulator folders";
    SetGeneral => "Geral", "General";
    SetGeneralSub => "Idioma, janela e preferências de conteúdo.", "Language, window and content preferences.";
    LanguageSub => "Português ou inglês", "English or Portuguese";
    SetMicaSub => "Só no Windows 11", "Windows 11 only";
    SetNsfw => "Ocultar conteúdo adulto (+18)", "Hide adult content (18+)";
    SetNsfwSub => "Vale para o GameBanana", "Applies to GameBanana";
    SetCheckNow => "Verificar agora", "Check now";
    SetEmus => "Emuladores", "Emulators";
    SetActive => "Ativo", "Active";
    SetFoldersSub => "Onde o app procura seus jogos e mods. O emulador ativo é usado na tela Mods.", "Where the app looks for your games and mods. The active emulator is used on the Mods screen.";
    SetCatalogSub => "A lista de mods e a ferramenta de compressão.", "The mod list and the compression tool.";
    SetCatalogRow => "Catálogo", "Catalog";
    SetCatalogInfo => "Atualizado em {date} · cache de {size}", "Updated {date} · {size} cache";
    SetNszHint => "Baixa no primeiro uso", "Downloads on first use";
    SetNszInfo => "{size} · baixa de novo no próximo uso", "{size} · downloads again on next use";
    GuideStart => "Primeiros passos", "Getting started";
    GuideSub => "Quatro passos, de escolher um jogo a ligar e desligar mods.", "Four steps, from picking a game to turning mods on and off.";
    GuideReplay => "Refazer configuração", "Replay setup";
    G1b => "Os jogos ficam na lista à esquerda. Falta algum? Abra-o uma vez no emulador.", "Your games are in the list on the left. Missing one? Open it once in the emulator.";
    G3t => "Ligue ou desligue mods", "Turn mods on or off";
    G3b => "Feche o emulador e use a chave na lista de instalados.", "Close the emulator, then use the switch in the installed list.";
    G4t => "Faça backup do save", "Back up your save";
    G4b => "Abra Saves na página do jogo antes de testar um mod novo.", "Open Saves on the game page before trying a new mod.";
    GuideTrouble => "Problemas comuns", "Troubleshooting";
    T1t => "Um jogo não aparece na lista", "A game is missing from the list";
    T1b => "Abra-o uma vez no emulador e adicione sua pasta de jogos.", "Open it once in the emulator, then add your games folder.";
    T2t => "A pasta do emulador não foi encontrada", "The emulator folder was not found";
    T2b => "Abra o emulador uma vez e escolha a pasta de dados dele.", "Open the emulator once, then choose its data folder.";
    T3t => "Mods do Smash não carregam", "Smash mods do not load";
    T3b => "Mods ARCropolis precisam de Skyline e ARCropolis. Confira se as versões são compatíveis.", "ARCropolis mods need Skyline and ARCropolis. Check that the versions are compatible.";
    T4t => "O catálogo parece desatualizado", "The catalog looks outdated";
    T4b => "Baixe a lista de mods mais recente ou limpe o cache em Ajustes.", "Download the latest mod list, or clear the cache in Settings.";
    GuideSmash => "Dependências do Smash", "Smash dependencies";
    ChooseFolder => "Escolher pasta…", "Choose folder…";
    ObStep1 => "Boas-vindas", "Welcome";
    ObStep3 => "Como funciona", "How it works";
    ObStart => "Começar", "Get started";
    ObContinue => "Continuar com {emu}", "Continue with {emu}";
    ObEmuLater => "Você pode trocar de emulador depois, no topo da janela.", "You can switch emulators later, at the top of the window.";
    ObChange => "Trocar pasta", "Change folder";
    ObSet => "{emu} está configurado. Jogos encontrados: {n}.", "{emu} is set up. Games found: {n}.";
}

/// Traduz `k` no idioma `lang`. `{emu}` vem de `emu`; as demais variáveis vêm de `vars`.
/// Variável ausente vira string vazia.
pub fn t(lang: Lang, emu: &str, k: K, vars: &[(&str, &str)]) -> String {
    let raw = k.raw(lang);
    let mut out = String::with_capacity(raw.len() + 16);
    let mut rest = raw;
    while let Some(a) = rest.find('{') {
        out.push_str(&rest[..a]);
        let after = &rest[a + 1..];
        let Some(b) = after.find('}') else {
            out.push_str(&rest[a..]);
            return out;
        };
        let name = &after[..b];
        if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            let val = if name == "emu" {
                emu
            } else {
                vars.iter().find(|(n, _)| *n == name).map(|(_, v)| *v).unwrap_or("")
            };
            out.push_str(val);
        } else {
            out.push('{');
            out.push_str(name);
            out.push('}');
        }
        rest = &after[b + 1..];
    }
    out.push_str(rest);
    out
}

/// Pares (mensagem em português do backend, tradução em inglês).
const ERR_EN: &[(&str, &str)] = &[
    ("Falha ao remover ", "Failed to remove "),
    ("Falha ao salvar configuração do emulador: ", "Failed to save emulator config: "),
    ("Falha ao ler configuração do emulador: ", "Failed to read emulator config: "),
    ("Falha ao criar pasta de configuração do Ryujinx: ", "Failed to create Ryujinx config directory: "),
    ("Falha ao ler updates.json do Ryujinx: ", "Failed to read Ryujinx updates.json: "),
    ("updates.json corrompido: ", "corrupt updates.json: "),
    ("Falha ao serializar updates.json: ", "Failed to serialize updates.json: "),
    ("Falha ao gravar updates.json do Ryujinx: ", "Failed to write Ryujinx updates.json: "),
    ("Falha ao procurar atualização: ", "Failed to check for updates: "),
    ("Falha ao atualizar", "Update failed"),
    ("Nenhuma atualização disponível", "No update available"),
    ("Assinatura da atualização inválida", "Invalid update signature"),
    ("Falha de rede: ", "Network error: "),
    ("Limite da API do GitHub atingido. Tente novamente mais tarde.", "GitHub API rate limit reached. Try again later."),
    ("GitHub respondeu HTTP ", "GitHub responded HTTP "),
    ("Resposta inválida: ", "Invalid response: "),
    ("Árvore do repositório truncada", "Repository tree truncated"),
    ("Falha ao gravar cache: ", "Failed to write cache: "),
    ("Falha ao salvar manifesto: ", "Failed to save manifest: "),
    ("Falha ao baixar ", "Failed to download "),
    ("Falha ao extrair ", "Failed to extract "),
    ("Falha ao ler o pacote de traduções: ", "Failed to read the translation pack: "),
    ("diretório central inválido", "invalid zip directory"),
    ("Pacote de traduções vazio", "Translation pack is empty"),
    ("tamanho excede o limite", "size exceeds the limit"),
    ("Este mod é de outro jogo", "This mod belongs to a different game"),
    ("TID inválido", "Invalid title ID"),
    ("Falha ao abrir rar: ", "Failed to open rar: "),
    ("Falha ao ler rar: ", "Failed to read rar: "),
    ("Arquivo do jogo não encontrado nas pastas de jogos do emulador", "Game file not found in the emulator's game folders"),
    ("Arquivo do jogo inválido", "Invalid game file"),
    ("Jogo compactado (nsz/xcz): descomprima na aba NSZ para iniciar", "Compressed game (nsz/xcz): decompress it in the NSZ tab to launch"),
    ("Executável do emulador inválido", "Invalid emulator executable"),
    ("Executável do emulador não encontrado", "Emulator executable not found"),
    ("Falha ao iniciar o emulador: ", "Failed to start the emulator: "),
    ("Formato não suportado", "Unsupported format"),
    ("Mod não encontrado no catálogo", "Mod not found in catalog"),
    ("Falha ao criar pasta temporária: ", "Failed to create temp folder: "),
    ("Layout do mod não reconhecido. Abra a página do mod.", "Unrecognized mod layout. Open the mod page."),
    ("ARCropolis requer Super Smash Bros. Ultimate.", "ARCropolis requires Super Smash Bros. Ultimate."),
    ("ARCropolis não é compatível com este emulador.", "ARCropolis is not compatible with this emulator."),
    ("Skyline/ARCropolis não encontrados na SD emulada:", "Skyline/ARCropolis not found on the emulated SD card:"),
    ("Pacote do Skyline/ARCropolis em formato inesperado", "Unexpected Skyline/ARCropolis package format"),
    ("Pasta de destino já existe:", "Destination folder already exists:"),
    ("GameBanana respondeu HTTP ", "GameBanana responded HTTP "),
    ("GameBanana limitou os pedidos; tente de novo em ", "GameBanana is rate limiting requests; try again in "),
    ("Nenhum pacote compatível neste mod do GameBanana", "No compatible package in this GameBanana mod"),
    ("Nenhuma pasta romfs/exefs encontrada no arquivo", "No romfs/exefs folder found in the archive"),
    ("Arquivo inválido", "Invalid file"),
    ("Falha ao mover arquivo: ", "Failed to move file: "),
    ("Instalação pendente não encontrada", "Pending install not found"),
    ("Pasta não foi instalada pelo Eden Mod Manager", "Folder was not installed by Eden Mod Manager"),
    ("Falha ao remover: ", "Failed to remove: "),
    ("Pasta do emulador não configurada", "Emulator folder not configured"),
    ("Pasta inválida (esperado config/qt-config.ini ou load/)", "Invalid folder (expected config/qt-config.ini or load/)"),
    ("Pasta inválida (esperado Config.json ou mods/)", "Invalid folder (expected Config.json or mods/)"),
    ("nsz não disponível para esta plataforma", "nsz is not available for this platform"),
    ("Operação inválida", "Invalid operation"),
    ("Verificar não está disponível neste computador (nsz 4.6)", "Verify is not available on this computer (nsz 4.6)"),
    ("Arquivo não encontrado", "File not found"),
    ("Falha ao executar nsz: ", "Failed to run nsz: "),
    ("prod.keys não encontrado em ", "prod.keys not found in "),
    (". Configure as chaves no emulador primeiro.", ". Set up keys in the emulator first."),
    ("Feche o emulador antes de instalar um save game.", "Close the emulator before installing a save game."),
    ("Pasta de saves do emulador não encontrada. Inicie o jogo ao menos uma vez.", "Emulator save folder not found. Start the game at least once."),
    ("Nenhum perfil de usuário encontrado no emulador. Inicie o jogo ao menos uma vez.", "No user profile found in emulator. Start the game at least once."),
    ("Falha ao criar backup do save: ", "Failed to create save backup: "),
    ("Falha ao copiar arquivo de save: ", "Failed to copy save file: "),
    ("Saves de jogos não podem ser desativados", "Game saves cannot be disabled"),
    ("Múltiplos perfis de usuário encontrados com save deste jogo. Destino ambíguo.", "Multiple user profiles found with save data for this game. Destination ambiguous."),
    ("Pasta de save deste jogo não encontrada nos perfis. Inicie o jogo ao menos uma vez no emulador.", "Save folder for this game not found in profiles. Start the game at least once in the emulator."),
    ("Save deste jogo não encontrado no Ryujinx. Inicie o jogo ao menos uma vez no emulador.", "Save data for this game not found in Ryujinx. Start the game at least once in the emulator."),
    ("Pasta do app não encontrada", "App folder not found"),
    ("Falha ao salvar preferências: ", "Failed to save preferences: "),
    ("O pacote novo tem outro formato. Remova o mod e instale de novo.", "The new package uses a different format. Remove the mod and install it again."),
    ("Esta variante já está instalada. Remova uma das cópias.", "This variant is already installed. Remove one of the copies."),
    ("Feche o emulador antes de ativar ou desativar um mod.", "Close the emulator before enabling or disabling a mod."),
    ("Feche o emulador antes de fazer backup ou restaurar um save.", "Close the emulator before backing up or restoring a save."),
    ("Feche o emulador antes de trocar de perfil.", "Close the emulator before switching profiles."),
    ("Falha ao verificar se o emulador está aberto: ", "Failed to check whether the emulator is open: "),
    ("Nenhum save encontrado para este jogo", "No save found for this game"),
    ("Backup não encontrado", "Backup not found"),
    ("Falha ao restaurar save: ", "Failed to restore save: "),
    ("Falha ao ler pasta de saves: ", "Failed to read save folder: "),
    ("Falha ao aplicar save: ", "Failed to apply save: "),
    ("outro programa está usando a pasta do save. Feche-o e tente de novo.", "another program is using the save folder. Close it and try again."),
    ("o save atual não é uma pasta", "the current save is not a folder"),
    ("o caminho não é uma pasta", "the path is not a folder"),
    ("Pasta pai de save inválida", "Invalid save parent folder"),
    ("Nome de perfil inválido", "Invalid profile name"),
    ("Perfil não encontrado", "Profile not found"),
    ("Falha ao ler perfis: ", "Failed to read profiles: "),
    ("Falha ao salvar perfis: ", "Failed to save profiles: "),
];

/// Erros do backend chegam em português; em inglês, troca a primeira ocorrência de cada par conhecido.
pub fn tr_err(lang: Lang, msg: &str) -> String {
    if lang != Lang::En {
        return msg.to_string();
    }
    let mut m = msg.to_string();
    for (pt, en) in ERR_EN {
        if let Some(pos) = m.find(pt) {
            m.replace_range(pos..pos + pt.len(), en);
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(s: &str) -> std::collections::BTreeSet<&str> {
        let mut out = std::collections::BTreeSet::new();
        let mut rest = s;
        while let Some(a) = rest.find('{') {
            let after = &rest[a + 1..];
            let Some(b) = after.find('}') else { break };
            out.insert(&after[..b]);
            rest = &after[b + 1..];
        }
        out
    }

    #[test]
    fn tables_have_same_length_and_nonempty_entries() {
        assert_eq!(PT_TABLE.len(), EN_TABLE.len());
        assert!(PT_TABLE.len() >= 200);
        for &k in K::ALL {
            let idx = k as usize;
            assert!(!PT_TABLE[idx].is_empty(), "{k:?} vazio em PT");
            assert!(!EN_TABLE[idx].is_empty(), "{k:?} vazio em EN");
        }
    }

    #[test]
    fn placeholders_match_between_languages() {
        for &k in K::ALL {
            let pt = placeholders(k.raw(Lang::Pt));
            let en = placeholders(k.raw(Lang::En));
            assert_eq!(pt, en, "{k:?}: {pt:?} != {en:?}");
        }
    }

    #[test]
    fn t_fills_emu_vars_and_leaves_unknown_empty() {
        assert_eq!(
            t(Lang::Pt, "Eden", K::NoEden, &[]),
            "Não encontrei a pasta de dados do Eden."
        );
        assert_eq!(
            t(Lang::En, "yuzu", K::Conflict, &[("folders", "romfs"), ("n", "3")]),
            "romfs: 3 file(s) in common"
        );
        assert_eq!(
            t(Lang::En, "Eden", K::EdenLabel, &[("path", "C:\\x")]),
            "Eden: C:\\x"
        );
        assert_eq!(t(Lang::Pt, "Eden", K::OnlyMatch, &[]), "Só compatíveis com v");
        assert_eq!(t(Lang::Pt, "Eden", K::UpdLatest, &[("v", "0.5.0")]), "Você já está na versão mais recente (0.5.0)");
    }

    #[test]
    fn tr_err_only_translates_in_english_first_match() {
        let msg = "Falha ao salvar preferências: disco cheio";
        assert_eq!(tr_err(Lang::Pt, msg), msg);
        assert_eq!(tr_err(Lang::En, msg), "Failed to save preferences: disco cheio");
        assert_eq!(tr_err(Lang::En, "Pasta do app não encontrada"), "App folder not found");
        assert_eq!(
            tr_err(Lang::En, "Arquivo do jogo não encontrado nas pastas de jogos do emulador"),
            "Game file not found in the emulator's game folders"
        );
        assert_eq!(tr_err(Lang::En, "Arquivo inválido e Arquivo inválido"), "Invalid file e Arquivo inválido");
    }
}
