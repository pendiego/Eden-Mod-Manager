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
    FilterGames => "Filtrar jogos…", "Filter games…";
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
    AddLocal => "Adicionar mod baixado…", "Add a downloaded mod…";
    ModArchive => "Mod (zip, 7z, rar)", "Mod (zip, 7z, rar)";
    UpdateAvailable => "Arquivo mais recente disponível", "Newer file available";
    UpdateCount => "{n} mod(s) com arquivo mais recente", "{n} mod(s) with a newer file";
    UpdateMod => "Atualizar", "Update";
    UpdateAll => "Atualizar todos ({n})", "Update all ({n})";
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
    FilterMods => "Filtrar mods…", "Filter mods…";
    SrcAll => "Todas as fontes", "All sources";
    ViewLabel => "Origem dos mods", "Mod origin";
    ViewRepo => "Repositório", "Repository";
    GbWarnTitle => "Conteúdo de terceiros.", "Third-party content.";
    GbWarn => "Estes mods não fazem parte do repositório do Eden Mod Manager: são enviados por usuários e hospedados no GameBanana. O app apenas baixa o arquivo de lá e o instala, sem revisar o conteúdo. Instale só de autores em quem você confia.", "These mods are not part of the Eden Mod Manager repository: they are uploaded by users and hosted on GameBanana. The app only downloads the file from there and installs it, without reviewing it. Only install from authors you trust.";
    GbWarnShort => "Mod de terceiros hospedado no GameBanana; o Eden Mod Manager não o revisa.", "Third-party mod hosted on GameBanana; Eden Mod Manager does not review it.";
    NszCompressedTitle => "Jogo compactado (NSZ / XCZ)", "Compressed game (NSZ / XCZ)";
    NszCompressedDesc => "Emuladores não iniciam jogos compactados diretamente. Descomprima para .nsp/.xci para jogar.", "Emulators cannot launch compressed games directly. Decompress to .nsp/.xci to play.";
    DecompressInNsz => "Descomprimir na aba NSZ", "Decompress in NSZ tab";
    UpdatePackageFound => "Pacote de update registrado no emulador", "Update package registered in emulator";
    UpdatePackageUnregistered => "Pacote de update encontrado (não registrado no emulador)", "Update package found (not registered in emulator)";
    UpdatePackageUnregisteredTip => "O arquivo de update foi localizado, mas não pôde ser gravado na configuração do emulador.", "The update file was located, but could not be written to the emulator configuration.";
    Dependencies => "Dependências externas", "External dependencies";
    DependenciesNotice => "Alguns mods de Super Smash Bros. Ultimate exigem Skyline + ARCropolis. O app instala os dois automaticamente.", "Some Super Smash Bros. Ultimate mods require Skyline + ARCropolis. The app installs both automatically.";
    DependenciesIntro => "Mods de Smash que usam ARCropolis precisam de Skyline e ARCropolis na SD emulada. Ao instalar ou ativar um mod ARCropolis, o app baixa as versões mais recentes do GitHub e instala o que faltar. Arquivos já presentes não são substituídos.", "Smash mods that use ARCropolis need Skyline and ARCropolis on the emulated SD card. When you install or enable an ARCropolis mod, the app downloads the latest versions from GitHub and installs whatever is missing. Files already present are not replaced.";
    DependenciesYuzu => "yuzu não é compatível com ARCropolis. Use Eden para seguir este guia.", "yuzu does not support ARCropolis. Use Eden to follow this guide.";
    DependenciesRyujinx => "O suporte a Skyline e ARCropolis no Ryujinx é limitado. Confira a compatibilidade das versões e do mod; estes passos não garantem que ele funcione.", "Skyline and ARCropolis support on Ryujinx is limited. Check the versions and the mod for compatibility; these steps do not guarantee that it will work.";
    DependenciesStep1 => "Instale os frameworks", "Install the frameworks";
    DependenciesAuto => "Feche o jogo e o emulador antes. O app instala o que faltar ao instalar ou ativar um mod ARCropolis; você também pode instalar agora.", "Close the game and emulator first. The app installs whatever is missing when you install or enable an ARCropolis mod; you can also install now.";
    DependenciesInstallNow => "Instalar Skyline + ARCropolis", "Install Skyline + ARCropolis";
    DependenciesReady => "Skyline e ARCropolis estão instalados na SD emulada.", "Skyline and ARCropolis are installed on the emulated SD card.";
    DependenciesMissing => "Ainda não instalado: {list}. O app instala automaticamente ao instalar ou ativar um mod ARCropolis.", "Not installed yet: {list}. The app installs it automatically when you install or enable an ARCropolis mod.";
    SkylineMissing => "Ainda não instalado: {list}. Os mods deste jogo usam plugins do Skyline; o app instala automaticamente ao instalá-los ou ativá-los.", "Not installed yet: {list}. This game's mods use Skyline plugins; the app installs it automatically when you install or enable them.";
    SkylineReady => "O Skyline está instalado para este jogo.", "Skyline is installed for this game.";
    SkylineInstallNow => "Instalar Skyline", "Install Skyline";
    DependenciesStep3 => "Confirme o carregamento", "Confirm the loader is running";
    DependenciesVerify => "Abra Smash e confira a indicação de versão do ARCropolis na tela de título. Se ela não aparecer, confira se as versões são compatíveis antes de instalar mods. Depois feche o jogo.", "Launch Smash and check for the ARCropolis version label on the title screen. If it is missing, check that the versions are compatible before installing mods. Then close the game.";
    DependenciesStep4 => "Instale e ative o mod", "Install and enable the mod";
    DependenciesInstall => "Instale o pacote pelo GameBanana ou pelo botão +; o app coloca os arquivos no lugar certo. Na primeira descoberta, pode ser necessário ativar o mod também no Mod Manager dentro do jogo.", "Install the package through GameBanana or the + button; the app puts the files in the right place. On first discovery, you may also need to enable the mod in the in-game Mod Manager.";
    DependenciesOther => "Mods de outros jogos também podem exigir loaders próprios. Consulte a página de cada mod; este aviso não detecta dependências desses jogos.", "Other games' mods may also require their own loaders. Consult each mod's page; this notice does not detect those games' dependencies.";
    SrcOfficial => "Oficial", "Official";
    OnlyMatch => "Só {v}", "Only {v}";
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
    SetAutoCheck => "Procurar atualizações ao abrir", "Check for updates on launch";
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
    GbUpdated => "Atualizado em {date}", "Updated {date}";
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
    SetCatalog => "Catálogo e cache", "Catalog and cache";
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
    InstalledNotice => "Instalado. Para ligar ou desligar, use o painel Instalados com o {emu} fechado.", "Installed. Turn it on or off in the Installed panel with {emu} closed.";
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
    ProfileManage => "Perfis…", "Profiles…";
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
    PickFile => "Escolher arquivo…", "Choose file…";
    SwitchGames => "Jogos Switch", "Switch games";
    DeleteOriginal => "Apagar original após sucesso", "Delete original after success";
    NszWhat => "O que é NSZ?", "What is NSZ?";
    TagBase => "Jogo", "Game";
    TagUpdate => "Atualização", "Update";
    TagDlc => "DLC", "DLC";
    FilterRoms => "Filtrar arquivos…", "Filter files…";
    RomCount => "{shown} de {total} arquivos", "{shown} of {total} files";
    QuickVerifyHint => "Usa verificação rápida antes de apagar.", "Runs a quick verification before deleting.";
    Compress => "Comprimir", "Compress";
    Decompress => "Descomprimir", "Decompress";
    Verify => "Verificar", "Verify";
    Info => "Info", "Info";
    NoRoms => "Nenhuma ROM nas pastas do {emu}. Use 'Escolher arquivo…'.", "No ROMs in {emu}'s folders. Use 'Choose file…'.";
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
    ObEmuText => "O app procurou as pastas de dados neste computador. Você pode trocar de emulador depois, no topo da janela.", "The app looked for data folders on this computer. You can switch emulators later, at the top of the window.";
    ObEmuScanning => "Procurando emuladores…", "Looking for emulators…";
    ObGames => "Jogos: {n}", "Games: {n}";
    ObReadyTitle => "Como instalar um mod", "How to install a mod";
    Ob1t => "Escolha um jogo", "Pick a game";
    Ob1b => "Os jogos do {emu} ficam na lista à esquerda. Se faltar algum, abra-o uma vez no emulador.", "Your {emu} games are in the list on the left. If one is missing, open it once in the emulator.";
    Ob2t => "Clique em Instalar", "Click Install";
    Ob2b => "Os mods vêm do repositório e do GameBanana. Troque de origem no topo da lista.", "Mods come from the repository and GameBanana. Switch between them at the top of the list.";
    Ob3t => "Ative ou desative quando quiser", "Turn mods on or off anytime";
    Ob3b => "Com o {emu} fechado, use o botão na lista de instalados. Também dá para mudar no {emu}, em Configurar jogo → Add-Ons.", "With {emu} closed, use the button in the installed list. You can also change it in {emu}, under Configure game → Add-Ons.";
    Ob3bRyu => "Com o Ryujinx fechado, use o botão na lista de instalados. Também dá para mudar no Ryujinx: botão direito no jogo → Gerenciar mods.", "With Ryujinx closed, use the button in the installed list. You can also change it in Ryujinx: right-click the game → Manage Mods.";
    Ob4t => "Comprimir jogos (opcional)", "Compress games (optional)";
    Ob4b => "A aba Compressão (NSZ) reduz o tamanho dos arquivos. Não é preciso para instalar mods.", "The Compression (NSZ) tab makes game files smaller. You don't need it to install mods.";
    ObStep => "Etapa {n} de {total}", "Step {n} of {total}";
    ObBack => "Voltar", "Back";
    ObNext => "Continuar", "Continue";
    ObFinish => "Concluir", "Finish";
    ObSkip => "Pular", "Skip";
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
        assert_eq!(t(Lang::Pt, "Eden", K::OnlyMatch, &[]), "Só ");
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
