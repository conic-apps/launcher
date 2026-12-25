// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The game screen: instances, the summary, the quick-join panel and the footer

/// DetailBody strings.
pub mod detail_body {
    use super::super::{Lang, active, pick};

    pub fn add_to_favorites() -> &'static str {
        pick(&TABLE_ADD_TO_FAVORITES, active())
    }

    pub fn add_to_favorites_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADD_TO_FAVORITES, lang)
    }

    static TABLE_ADD_TO_FAVORITES: [&str; Lang::COUNT] = [
        "添加到收藏夹",            // zh_cn
        "加入我的最愛",            // zh_tw
        "お気に入りに追加",        // ja_jp
        "즐겨찾기에 추가",         // ko_kr
        "Zu Favoriten hinzufügen", // de_de
        "Ajouter aux favoris",     // fr_fr
        "Añadir a favoritos",      // es_es
        "Adicionar aos favoritos", // pt_br
        "Добавить в избранное",    // ru_ru
        "Favorilere ekle",         // tr_tr
        "Dodaj do ulubionych",     // pl_pl
        "Add to favorites",        // en_us
    ];

    pub fn installed() -> &'static str {
        pick(&TABLE_INSTALLED, active())
    }

    pub fn installed_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALLED, lang)
    }

    static TABLE_INSTALLED: [&str; Lang::COUNT] = [
        "已安装：{}",           // zh_cn
        "已安裝：{}",           // zh_tw
        "インストール済み：{}", // ja_jp
        "설치됨: {}",           // ko_kr
        "Installiert: {}",      // de_de
        "Installé : {}",        // fr_fr
        "Instalado: {}",        // es_es
        "Instalado: {}",        // pt_br
        "Установлено: {}",      // ru_ru
        "Kurulu: {}",           // tr_tr
        "Zainstalowano: {}",    // pl_pl
        "Installed: {}",        // en_us
    ];

    pub fn remove_from_favorites() -> &'static str {
        pick(&TABLE_REMOVE_FROM_FAVORITES, active())
    }

    pub fn remove_from_favorites_in(lang: Lang) -> &'static str {
        pick(&TABLE_REMOVE_FROM_FAVORITES, lang)
    }

    static TABLE_REMOVE_FROM_FAVORITES: [&str; Lang::COUNT] = [
        "从收藏夹中移除",          // zh_cn
        "從我的最愛移除",          // zh_tw
        "お気に入りから削除",      // ja_jp
        "즐겨찾기에서 제거",       // ko_kr
        "Aus Favoriten entfernen", // de_de
        "Retirer des favoris",     // fr_fr
        "Quitar de favoritos",     // es_es
        "Remover dos favoritos",   // pt_br
        "Убрать из избранного",    // ru_ru
        "Favorilerden kaldır",     // tr_tr
        "Usuń z ulubionych",       // pl_pl
        "Remove from favorites",   // en_us
    ];
}

/// DetailPill strings.
pub mod detail_pill {
    use super::super::{Lang, active, pick};

    pub fn cancel() -> &'static str {
        pick(&TABLE_CANCEL, active())
    }

    pub fn cancel_in(lang: Lang) -> &'static str {
        pick(&TABLE_CANCEL, lang)
    }

    static TABLE_CANCEL: [&str; Lang::COUNT] = [
        "取消",       // zh_cn
        "取消",       // zh_tw
        "キャンセル", // ja_jp
        "취소",       // ko_kr
        "Abbrechen",  // de_de
        "Annuler",    // fr_fr
        "Cancelar",   // es_es
        "Cancelar",   // pt_br
        "Отмена",     // ru_ru
        "İptal",      // tr_tr
        "Anuluj",     // pl_pl
        "Cancel",     // en_us
    ];

    pub fn download() -> &'static str {
        pick(&TABLE_DOWNLOAD, active())
    }

    pub fn download_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOAD, lang)
    }

    static TABLE_DOWNLOAD: [&str; Lang::COUNT] = [
        "下载",          // zh_cn
        "下載",          // zh_tw
        "ダウンロード",  // ja_jp
        "다운로드",      // ko_kr
        "Herunterladen", // de_de
        "Télécharger",   // fr_fr
        "Descargar",     // es_es
        "Baixar",        // pt_br
        "Скачать",       // ru_ru
        "İndir",         // tr_tr
        "Pobierz",       // pl_pl
        "Download",      // en_us
    ];

    pub fn downloaded() -> &'static str {
        pick(&TABLE_DOWNLOADED, active())
    }

    pub fn downloaded_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADED, lang)
    }

    static TABLE_DOWNLOADED: [&str; Lang::COUNT] = [
        "已下载",           // zh_cn
        "已下載",           // zh_tw
        "ダウンロード済み", // ja_jp
        "다운로드됨",       // ko_kr
        "Heruntergeladen",  // de_de
        "Téléchargé",       // fr_fr
        "Descargado",       // es_es
        "Baixado",          // pt_br
        "Скачано",          // ru_ru
        "İndirildi",        // tr_tr
        "Pobrano",          // pl_pl
        "Downloaded",       // en_us
    ];

    pub fn remove() -> &'static str {
        pick(&TABLE_REMOVE, active())
    }

    pub fn remove_in(lang: Lang) -> &'static str {
        pick(&TABLE_REMOVE, lang)
    }

    static TABLE_REMOVE: [&str; Lang::COUNT] = [
        "删除",      // zh_cn
        "刪除",      // zh_tw
        "削除",      // ja_jp
        "삭제",      // ko_kr
        "Entfernen", // de_de
        "Supprimer", // fr_fr
        "Eliminar",  // es_es
        "Remover",   // pt_br
        "Удалить",   // ru_ru
        "Kaldır",    // tr_tr
        "Usuń",      // pl_pl
        "Remove",    // en_us
    ];
}

/// GameFooterBar strings.
pub mod game_footer_bar {
    use super::super::{Lang, active, pick};

    pub fn mods() -> &'static str {
        pick(&TABLE_MODS, active())
    }

    pub fn mods_in(lang: Lang) -> &'static str {
        pick(&TABLE_MODS, lang)
    }

    static TABLE_MODS: [&str; Lang::COUNT] = [
        "模组",   // zh_cn
        "模組",   // zh_tw
        "Mod",    // ja_jp
        "모드",   // ko_kr
        "Mods",   // de_de
        "Mods",   // fr_fr
        "Mods",   // es_es
        "Mods",   // pt_br
        "Моды",   // ru_ru
        "Modlar", // tr_tr
        "Mody",   // pl_pl
        "Mods",   // en_us
    ];

    pub fn new_instance() -> &'static str {
        pick(&TABLE_NEW_INSTANCE, active())
    }

    pub fn new_instance_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEW_INSTANCE, lang)
    }

    static TABLE_NEW_INSTANCE: [&str; Lang::COUNT] = [
        "创建新实例",        // zh_cn
        "建立新實例",        // zh_tw
        "新規インスタンス",  // ja_jp
        "새 인스턴스",       // ko_kr
        "Neue Instanz",      // de_de
        "Nouvelle instance", // fr_fr
        "Nueva instancia",   // es_es
        "Nova instância",    // pt_br
        "Новая сборка",      // ru_ru
        "Yeni örnek",        // tr_tr
        "Nowa instancja",    // pl_pl
        "New instance",      // en_us
    ];

    pub fn resource_packs() -> &'static str {
        pick(&TABLE_RESOURCE_PACKS, active())
    }

    pub fn resource_packs_in(lang: Lang) -> &'static str {
        pick(&TABLE_RESOURCE_PACKS, lang)
    }

    static TABLE_RESOURCE_PACKS: [&str; Lang::COUNT] = [
        "资源包",               // zh_cn
        "資源包",               // zh_tw
        "リソースパック",       // ja_jp
        "리소스 팩",            // ko_kr
        "Ressourcenpakete",     // de_de
        "Packs de ressources",  // fr_fr
        "Paquetes de recursos", // es_es
        "Pacotes de recursos",  // pt_br
        "Ресурспаки",           // ru_ru
        "Kaynak paketleri",     // tr_tr
        "Paczki zasobów",       // pl_pl
        "Resource packs",       // en_us
    ];

    pub fn saves() -> &'static str {
        pick(&TABLE_SAVES, active())
    }

    pub fn saves_in(lang: Lang) -> &'static str {
        pick(&TABLE_SAVES, lang)
    }

    static TABLE_SAVES: [&str; Lang::COUNT] = [
        "存档",               // zh_cn
        "存檔",               // zh_tw
        "ワールド",           // ja_jp
        "월드",               // ko_kr
        "Welten",             // de_de
        "Sauvegardes",        // fr_fr
        "Partidas guardadas", // es_es
        "Mundos",             // pt_br
        "Сохранения",         // ru_ru
        "Kayıtlar",           // tr_tr
        "Światy",             // pl_pl
        "Saves",              // en_us
    ];
}

/// GameInstallText strings.
pub mod game_install_text {
    use super::super::{Lang, active, pick};

    pub fn checking_java_runtime() -> &'static str {
        pick(&TABLE_CHECKING_JAVA_RUNTIME, active())
    }

    pub fn checking_java_runtime_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHECKING_JAVA_RUNTIME, lang)
    }

    static TABLE_CHECKING_JAVA_RUNTIME: [&str; Lang::COUNT] = [
        "检查 Java 运行环境",                   // zh_cn
        "檢查 Java 執行環境",                   // zh_tw
        "Javaランタイムを確認中",               // ja_jp
        "Java 런타임 확인 중",                  // ko_kr
        "Java-Laufzeitumgebung wird überprüft", // de_de
        "Vérification du runtime Java",         // fr_fr
        "Comprobando el runtime de Java",       // es_es
        "Verificando o runtime do Java",        // pt_br
        "Проверка среды Java",                  // ru_ru
        "Java çalışma ortamı kontrol ediliyor", // tr_tr
        "Sprawdzanie środowiska Java",          // pl_pl
        "Checking Java runtime",                // en_us
    ];

    pub fn downloading_java() -> &'static str {
        pick(&TABLE_DOWNLOADING_JAVA, active())
    }

    pub fn downloading_java_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_JAVA, lang)
    }

    static TABLE_DOWNLOADING_JAVA: [&str; Lang::COUNT] = [
        "下载 Java {0}/{1}",                  // zh_cn
        "下載 Java {0}/{1}",                  // zh_tw
        "Javaをダウンロード中 {0}/{1}",       // ja_jp
        "Java 다운로드 중 {0}/{1}",           // ko_kr
        "Java {0}/{1} wird heruntergeladen",  // de_de
        "Téléchargement de Java {0}/{1}",     // fr_fr
        "Descargando Java {0}/{1}",           // es_es
        "Baixando Java {0}/{1}",              // pt_br
        "Загрузка Java {0}/{1}",              // ru_ru
        "Java indiriliyor {0}/{1}",           // tr_tr
        "Pobieranie środowiska Java {0}/{1}", // pl_pl
        "Downloading Java {0}/{1}",           // en_us
    ];

    pub fn downloading_dependencies() -> &'static str {
        pick(&TABLE_DOWNLOADING_DEPENDENCIES, active())
    }

    pub fn downloading_dependencies_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_DEPENDENCIES, lang)
    }

    static TABLE_DOWNLOADING_DEPENDENCIES: [&str; Lang::COUNT] = [
        "下载依赖库",                            // zh_cn
        "下載相依元件",                          // zh_tw
        "依存関係をダウンロード中",              // ja_jp
        "종속성 다운로드 중",                    // ko_kr
        "Abhängigkeiten werden heruntergeladen", // de_de
        "Téléchargement des dépendances",        // fr_fr
        "Descargando dependencias",              // es_es
        "Baixando dependências",                 // pt_br
        "Загрузка зависимостей",                 // ru_ru
        "Bağımlılıklar indiriliyor",             // tr_tr
        "Pobieranie zależności",                 // pl_pl
        "Downloading dependencies",              // en_us
    ];

    pub fn downloading_installer() -> &'static str {
        pick(&TABLE_DOWNLOADING_INSTALLER, active())
    }

    pub fn downloading_installer_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_INSTALLER, lang)
    }

    static TABLE_DOWNLOADING_INSTALLER: [&str; Lang::COUNT] = [
        "下载 {0} 安装器",                         // zh_cn
        "下載 {0} 安裝程式",                       // zh_tw
        "{0} のインストーラーをダウンロード中",    // ja_jp
        "{0} 인스톨러 다운로드 중",                // ko_kr
        "{0}-Installer wird heruntergeladen",      // de_de
        "Téléchargement de l'installateur de {0}", // fr_fr
        "Descargando el instalador de {0}",        // es_es
        "Baixando o instalador de {0}",            // pt_br
        "Загрузка установщика {0}",                // ru_ru
        "{0} kurulum programı indiriliyor",        // tr_tr
        "Pobieranie instalatora {0}",              // pl_pl
        "Downloading {0} installer",               // en_us
    ];

    pub fn installing() -> &'static str {
        pick(&TABLE_INSTALLING, active())
    }

    pub fn installing_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALLING, lang)
    }

    static TABLE_INSTALLING: [&str; Lang::COUNT] = [
        "安装 {0}",             // zh_cn
        "安裝 {0}",             // zh_tw
        "{0} をインストール中", // ja_jp
        "{0} 설치 중",          // ko_kr
        "{0} wird installiert", // de_de
        "Installation de {0}",  // fr_fr
        "Instalando {0}",       // es_es
        "Instalando {0}",       // pt_br
        "Установка {0}",        // ru_ru
        "{0} kuruluyor",        // tr_tr
        "Instalowanie {0}",     // pl_pl
        "Installing {0}",       // en_us
    ];

    pub fn preparing_download() -> &'static str {
        pick(&TABLE_PREPARING_DOWNLOAD, active())
    }

    pub fn preparing_download_in(lang: Lang) -> &'static str {
        pick(&TABLE_PREPARING_DOWNLOAD, lang)
    }

    static TABLE_PREPARING_DOWNLOAD: [&str; Lang::COUNT] = [
        "准备下载",                      // zh_cn
        "準備下載",                      // zh_tw
        "ダウンロードを準備中",          // ja_jp
        "다운로드 준비 중",              // ko_kr
        "Download wird vorbereitet",     // de_de
        "Préparation du téléchargement", // fr_fr
        "Preparando descarga",           // es_es
        "Preparando download",           // pt_br
        "Подготовка к загрузке",         // ru_ru
        "İndirme hazırlanıyor",          // tr_tr
        "Przygotowywanie pobierania",    // pl_pl
        "Preparing download",            // en_us
    ];

    pub fn running_installer() -> &'static str {
        pick(&TABLE_RUNNING_INSTALLER, active())
    }

    pub fn running_installer_in(lang: Lang) -> &'static str {
        pick(&TABLE_RUNNING_INSTALLER, lang)
    }

    static TABLE_RUNNING_INSTALLER: [&str; Lang::COUNT] = [
        "运行 {0} installer：{1}",                  // zh_cn
        "正在執行 {0} 安裝程式：{1}",               // zh_tw
        "{0} のインストーラーを実行中: {1}",        // ja_jp
        "{0} 인스톨러 실행 중: {1}",                // ko_kr
        "{0}-Installer wird ausgeführt: {1}",       // de_de
        "Exécution de l'installateur de {0} : {1}", // fr_fr
        "Ejecutando el instalador de {0}: {1}",     // es_es
        "Executando o instalador de {0}: {1}",      // pt_br
        "Запуск установщика {0}: {1}",              // ru_ru
        "{0} kurulum programı çalıştırılıyor: {1}", // tr_tr
        "Uruchamianie instalatora {0}: {1}",        // pl_pl
        "Running {0} installer: {1}",               // en_us
    ];

    pub fn verifying_game_files() -> &'static str {
        pick(&TABLE_VERIFYING_GAME_FILES, active())
    }

    pub fn verifying_game_files_in(lang: Lang) -> &'static str {
        pick(&TABLE_VERIFYING_GAME_FILES, lang)
    }

    static TABLE_VERIFYING_GAME_FILES: [&str; Lang::COUNT] = [
        "校验游戏文件",                     // zh_cn
        "驗證遊戲檔案",                     // zh_tw
        "ゲームファイルを検証中",           // ja_jp
        "게임 파일 검증 중",                // ko_kr
        "Spieldateien werden überprüft",    // de_de
        "Vérification des fichiers du jeu", // fr_fr
        "Verificando archivos del juego",   // es_es
        "Verificando arquivos do jogo",     // pt_br
        "Проверка файлов игры",             // ru_ru
        "Oyun dosyaları doğrulanıyor",      // tr_tr
        "Weryfikowanie plików gry",         // pl_pl
        "Verifying game files",             // en_us
    ];

    pub fn downloading_game_files() -> &'static str {
        pick(&TABLE_DOWNLOADING_GAME_FILES, active())
    }

    pub fn downloading_game_files_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_GAME_FILES, lang)
    }

    static TABLE_DOWNLOADING_GAME_FILES: [&str; Lang::COUNT] = [
        "下载游戏文件 {0} / {1}",                        // zh_cn
        "下載遊戲檔案 {0} / {1}",                        // zh_tw
        "ゲームファイルをダウンロード中 {0} / {1}",      // ja_jp
        "게임 파일 다운로드 중 {0} / {1}",               // ko_kr
        "Spieldateien werden heruntergeladen {0} / {1}", // de_de
        "Téléchargement des fichiers du jeu {0} / {1}",  // fr_fr
        "Descargando archivos del juego {0} / {1}",      // es_es
        "Baixando arquivos do jogo {0} / {1}",           // pt_br
        "Загрузка файлов игры {0} / {1}",                // ru_ru
        "Oyun dosyaları indiriliyor {0} / {1}",          // tr_tr
        "Pobieranie plików gry {0} / {1}",               // pl_pl
        "Downloading game files {0} / {1}",              // en_us
    ];

    pub fn preparing() -> &'static str {
        pick(&TABLE_PREPARING, active())
    }

    pub fn preparing_in(lang: Lang) -> &'static str {
        pick(&TABLE_PREPARING, lang)
    }

    static TABLE_PREPARING: [&str; Lang::COUNT] = [
        "正在准备",         // zh_cn
        "正在準備",         // zh_tw
        "準備中",           // ja_jp
        "준비 중",          // ko_kr
        "Wird vorbereitet", // de_de
        "Préparation",      // fr_fr
        "Preparando",       // es_es
        "Preparando",       // pt_br
        "Подготовка",       // ru_ru
        "Hazırlanıyor",     // tr_tr
        "Przygotowywanie",  // pl_pl
        "Preparing",        // en_us
    ];
}

/// GameTime strings.
pub mod game_time {
    use super::super::{Lang, active, pick};

    pub fn n_1_hour_ago() -> &'static str {
        pick(&TABLE_N_1_HOUR_AGO, active())
    }

    pub fn n_1_hour_ago_in(lang: Lang) -> &'static str {
        pick(&TABLE_N_1_HOUR_AGO, lang)
    }

    static TABLE_N_1_HOUR_AGO: [&str; Lang::COUNT] = [
        "1 小时前",       // zh_cn
        "1 小時前",       // zh_tw
        "1時間前",        // ja_jp
        "1시간 전",       // ko_kr
        "vor 1 Stunde",   // de_de
        "il y a 1 heure", // fr_fr
        "hace 1 hora",    // es_es
        "há 1 hora",      // pt_br
        "1 час назад",    // ru_ru
        "1 saat önce",    // tr_tr
        "1 godzinę temu", // pl_pl
        "1 hour ago",     // en_us
    ];

    pub fn just_now() -> &'static str {
        pick(&TABLE_JUST_NOW, active())
    }

    pub fn just_now_in(lang: Lang) -> &'static str {
        pick(&TABLE_JUST_NOW, lang)
    }

    static TABLE_JUST_NOW: [&str; Lang::COUNT] = [
        "刚刚",          // zh_cn
        "剛剛",          // zh_tw
        "たった今",      // ja_jp
        "방금 전",       // ko_kr
        "Gerade eben",   // de_de
        "À l'instant",   // fr_fr
        "Justo ahora",   // es_es
        "Agora mesmo",   // pt_br
        "Только что",    // ru_ru
        "Az önce",       // tr_tr
        "Właśnie teraz", // pl_pl
        "Just now",      // en_us
    ];

    pub fn never_played() -> &'static str {
        pick(&TABLE_NEVER_PLAYED, active())
    }

    pub fn never_played_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEVER_PLAYED, lang)
    }

    static TABLE_NEVER_PLAYED: [&str; Lang::COUNT] = [
        "从未运行",               // zh_cn
        "從未遊玩",               // zh_tw
        "未プレイ",               // ja_jp
        "플레이 기록 없음",       // ko_kr
        "Nie gespielt",           // de_de
        "Jamais joué",            // fr_fr
        "Nunca jugado",           // es_es
        "Nunca jogada",           // pt_br
        "Никогда не запускалась", // ru_ru
        "Hiç oynanmadı",          // tr_tr
        "Nigdy nie grano",        // pl_pl
        "Never played",           // en_us
    ];

    pub fn yesterday() -> &'static str {
        pick(&TABLE_YESTERDAY, active())
    }

    pub fn yesterday_in(lang: Lang) -> &'static str {
        pick(&TABLE_YESTERDAY, lang)
    }

    static TABLE_YESTERDAY: [&str; Lang::COUNT] = [
        "昨天",      // zh_cn
        "昨天",      // zh_tw
        "昨日",      // ja_jp
        "어제",      // ko_kr
        "Gestern",   // de_de
        "Hier",      // fr_fr
        "Ayer",      // es_es
        "Ontem",     // pt_br
        "Вчера",     // ru_ru
        "Dün",       // tr_tr
        "Wczoraj",   // pl_pl
        "Yesterday", // en_us
    ];

    pub fn hours_ago() -> &'static str {
        pick(&TABLE_HOURS_AGO, active())
    }

    pub fn hours_ago_in(lang: Lang) -> &'static str {
        pick(&TABLE_HOURS_AGO, lang)
    }

    static TABLE_HOURS_AGO: [&str; Lang::COUNT] = [
        "{} 小时前",        // zh_cn
        "{} 小時前",        // zh_tw
        "{}時間前",         // ja_jp
        "{}시간 전",        // ko_kr
        "vor {} Stunden",   // de_de
        "il y a {} heures", // fr_fr
        "hace {} horas",    // es_es
        "há {} horas",      // pt_br
        "{} часов назад",   // ru_ru
        "{} saat önce",     // tr_tr
        "{} godzin temu",   // pl_pl
        "{} hours ago",     // en_us
    ];

    pub fn hours() -> &'static str {
        pick(&TABLE_HOURS, active())
    }

    pub fn hours_in(lang: Lang) -> &'static str {
        pick(&TABLE_HOURS, lang)
    }

    static TABLE_HOURS: [&str; Lang::COUNT] = [
        "{} 小时",  // zh_cn
        "{} 小時",  // zh_tw
        "{} 時間",  // ja_jp
        "{}시간",   // ko_kr
        "{} Std.",  // de_de
        "{} h",     // fr_fr
        "{} h",     // es_es
        "{} h",     // pt_br
        "{} ч",     // ru_ru
        "{} sa",    // tr_tr
        "{} godz.", // pl_pl
        "{} hr",    // en_us
    ];

    pub fn minutes() -> &'static str {
        pick(&TABLE_MINUTES, active())
    }

    pub fn minutes_in(lang: Lang) -> &'static str {
        pick(&TABLE_MINUTES, lang)
    }

    static TABLE_MINUTES: [&str; Lang::COUNT] = [
        "{} 分钟", // zh_cn
        "{} 分鐘", // zh_tw
        "{} 分",   // ja_jp
        "{}분",    // ko_kr
        "{} Min.", // de_de
        "{} min",  // fr_fr
        "{} min",  // es_es
        "{} min",  // pt_br
        "{} мин",  // ru_ru
        "{} dk",   // tr_tr
        "{} min",  // pl_pl
        "{} min",  // en_us
    ];

    pub fn seconds_short() -> &'static str {
        pick(&TABLE_SECONDS_SHORT, active())
    }

    pub fn seconds_short_in(lang: Lang) -> &'static str {
        pick(&TABLE_SECONDS_SHORT, lang)
    }

    static TABLE_SECONDS_SHORT: [&str; Lang::COUNT] = [
        "{} s", // zh_cn
        "{} s", // zh_tw
        "{} s", // ja_jp
        "{} s", // ko_kr
        "{} s", // de_de
        "{} s", // fr_fr
        "{} s", // es_es
        "{} s", // pt_br
        "{} s", // ru_ru
        "{} s", // tr_tr
        "{} s", // pl_pl
        "{} s", // en_us
    ];

    pub fn seconds() -> &'static str {
        pick(&TABLE_SECONDS, active())
    }

    pub fn seconds_in(lang: Lang) -> &'static str {
        pick(&TABLE_SECONDS, lang)
    }

    static TABLE_SECONDS: [&str; Lang::COUNT] = [
        "{} 秒",   // zh_cn
        "{} 秒",   // zh_tw
        "{} 秒",   // ja_jp
        "{}초",    // ko_kr
        "{} Sek.", // de_de
        "{} s",    // fr_fr
        "{} seg",  // es_es
        "{} seg",  // pt_br
        "{} с",    // ru_ru
        "{} sn",   // tr_tr
        "{} s",    // pl_pl
        "{} sec",  // en_us
    ];

    pub fn month_day() -> &'static str {
        pick(&TABLE_MONTH_DAY, active())
    }

    pub fn month_day_in(lang: Lang) -> &'static str {
        pick(&TABLE_MONTH_DAY, lang)
    }

    static TABLE_MONTH_DAY: [&str; Lang::COUNT] = [
        "{0}月{1}日",  // zh_cn
        "{0}月{1}日",  // zh_tw
        "{0}月{1}日",  // ja_jp
        "{0}월 {1}일", // ko_kr
        "{1}.{0}.",    // de_de
        "{1}/{0}",     // fr_fr
        "{1}/{0}",     // es_es
        "{1}/{0}",     // pt_br
        "{1}.{0}",     // ru_ru
        "{1}.{0}",     // tr_tr
        "{1}.{0}",     // pl_pl
        "{}/{}",       // en_us
    ];

    pub fn month_day_year() -> &'static str {
        pick(&TABLE_MONTH_DAY_YEAR, active())
    }

    pub fn month_day_year_in(lang: Lang) -> &'static str {
        pick(&TABLE_MONTH_DAY_YEAR, lang)
    }

    static TABLE_MONTH_DAY_YEAR: [&str; Lang::COUNT] = [
        "{2}年{0}月{1}日",   // zh_cn
        "{2}年{0}月{1}日",   // zh_tw
        "{2}年{0}月{1}日",   // ja_jp
        "{2}년 {0}월 {1}일", // ko_kr
        "{1}.{0}.{2}",       // de_de
        "{1}/{0}/{2}",       // fr_fr
        "{1}/{0}/{2}",       // es_es
        "{1}/{0}/{2}",       // pt_br
        "{1}.{0}.{2}",       // ru_ru
        "{1}.{0}.{2}",       // tr_tr
        "{1}.{0}.{2}",       // pl_pl
        "{}/{}/{}",          // en_us
    ];
}

/// InstanceGroupRow strings.
pub mod instance_group_row {
    use super::super::{Lang, active, pick};

    pub fn all_instances() -> &'static str {
        pick(&TABLE_ALL_INSTANCES, active())
    }

    pub fn all_instances_in(lang: Lang) -> &'static str {
        pick(&TABLE_ALL_INSTANCES, lang)
    }

    static TABLE_ALL_INSTANCES: [&str; Lang::COUNT] = [
        "全部实例",             // zh_cn
        "全部實例",             // zh_tw
        "すべてのインスタンス", // ja_jp
        "모든 인스턴스",        // ko_kr
        "Alle Instanzen",       // de_de
        "Toutes les instances", // fr_fr
        "Todas las instancias", // es_es
        "Todas as instâncias",  // pt_br
        "Все сборки",           // ru_ru
        "Tüm örnekler",         // tr_tr
        "Wszystkie instancje",  // pl_pl
        "All instances",        // en_us
    ];

    pub fn favorites() -> &'static str {
        pick(&TABLE_FAVORITES, active())
    }

    pub fn favorites_in(lang: Lang) -> &'static str {
        pick(&TABLE_FAVORITES, lang)
    }

    static TABLE_FAVORITES: [&str; Lang::COUNT] = [
        "收藏夹",     // zh_cn
        "我的最愛",   // zh_tw
        "お気に入り", // ja_jp
        "즐겨찾기",   // ko_kr
        "Favoriten",  // de_de
        "Favoris",    // fr_fr
        "Favoritos",  // es_es
        "Favoritos",  // pt_br
        "Избранное",  // ru_ru
        "Favoriler",  // tr_tr
        "Ulubione",   // pl_pl
        "Favorites",  // en_us
    ];
}

/// InstanceListCard strings.
pub mod instance_list_card {
    use super::super::{Lang, active, pick};

    pub fn last_played() -> &'static str {
        pick(&TABLE_LAST_PLAYED, active())
    }

    pub fn last_played_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAST_PLAYED, lang)
    }

    static TABLE_LAST_PLAYED: [&str; Lang::COUNT] = [
        "上次运行：",         // zh_cn
        "上次遊玩：",         // zh_tw
        "最終プレイ: ",       // ja_jp
        "마지막 플레이: ",    // ko_kr
        "Zuletzt gespielt: ", // de_de
        "Dernière partie : ", // fr_fr
        "Última partida: ",   // es_es
        "Última partida: ",   // pt_br
        "Последний запуск: ", // ru_ru
        "Son oynanma: ",      // tr_tr
        "Ostatnio grano: ",   // pl_pl
        "Last played: ",      // en_us
    ];
}

/// InstanceMenu strings.
pub mod instance_menu {
    use super::super::{Lang, active, pick};

    pub fn launch() -> &'static str {
        pick(&TABLE_LAUNCH, active())
    }

    pub fn launch_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAUNCH, lang)
    }

    static TABLE_LAUNCH: [&str; Lang::COUNT] = [
        "启动",      // zh_cn
        "啟動",      // zh_tw
        "起動",      // ja_jp
        "실행",      // ko_kr
        "Starten",   // de_de
        "Lancer",    // fr_fr
        "Iniciar",   // es_es
        "Iniciar",   // pt_br
        "Запустить", // ru_ru
        "Başlat",    // tr_tr
        "Uruchom",   // pl_pl
        "Launch",    // en_us
    ];

    pub fn stop() -> &'static str {
        pick(&TABLE_STOP, active())
    }

    pub fn stop_in(lang: Lang) -> &'static str {
        pick(&TABLE_STOP, lang)
    }

    static TABLE_STOP: [&str; Lang::COUNT] = [
        "停止",       // zh_cn
        "停止",       // zh_tw
        "停止",       // ja_jp
        "중지",       // ko_kr
        "Beenden",    // de_de
        "Arrêter",    // fr_fr
        "Detener",    // es_es
        "Parar",      // pt_br
        "Остановить", // ru_ru
        "Durdur",     // tr_tr
        "Zatrzymaj",  // pl_pl
        "Stop",       // en_us
    ];

    pub fn download() -> &'static str {
        pick(&TABLE_DOWNLOAD, active())
    }

    pub fn download_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOAD, lang)
    }

    static TABLE_DOWNLOAD: [&str; Lang::COUNT] = [
        "下载",          // zh_cn
        "下載",          // zh_tw
        "ダウンロード",  // ja_jp
        "다운로드",      // ko_kr
        "Herunterladen", // de_de
        "Télécharger",   // fr_fr
        "Descargar",     // es_es
        "Baixar",        // pt_br
        "Скачать",       // ru_ru
        "İndir",         // tr_tr
        "Pobierz",       // pl_pl
        "Download",      // en_us
    ];

    pub fn cancel() -> &'static str {
        pick(&TABLE_CANCEL, active())
    }

    pub fn cancel_in(lang: Lang) -> &'static str {
        pick(&TABLE_CANCEL, lang)
    }

    static TABLE_CANCEL: [&str; Lang::COUNT] = [
        "取消",       // zh_cn
        "取消",       // zh_tw
        "キャンセル", // ja_jp
        "취소",       // ko_kr
        "Abbrechen",  // de_de
        "Annuler",    // fr_fr
        "Cancelar",   // es_es
        "Cancelar",   // pt_br
        "Отмена",     // ru_ru
        "İptal",      // tr_tr
        "Anuluj",     // pl_pl
        "Cancel",     // en_us
    ];

    pub fn instance_settings() -> &'static str {
        pick(&TABLE_INSTANCE_SETTINGS, active())
    }

    pub fn instance_settings_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTANCE_SETTINGS, lang)
    }

    static TABLE_INSTANCE_SETTINGS: [&str; Lang::COUNT] = [
        "实例设置",                   // zh_cn
        "實例設定",                   // zh_tw
        "インスタンス設定",           // ja_jp
        "인스턴스 설정",              // ko_kr
        "Instanzeinstellungen",       // de_de
        "Paramètres de l'instance",   // fr_fr
        "Ajustes de la instancia",    // es_es
        "Configurações da instância", // pt_br
        "Настройки сборки",           // ru_ru
        "Örnek ayarları",             // tr_tr
        "Ustawienia instancji",       // pl_pl
        "Instance settings",          // en_us
    ];

    pub fn add_to_favorites() -> &'static str {
        pick(&TABLE_ADD_TO_FAVORITES, active())
    }

    pub fn add_to_favorites_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADD_TO_FAVORITES, lang)
    }

    static TABLE_ADD_TO_FAVORITES: [&str; Lang::COUNT] = [
        "添加到收藏夹",            // zh_cn
        "加入我的最愛",            // zh_tw
        "お気に入りに追加",        // ja_jp
        "즐겨찾기에 추가",         // ko_kr
        "Zu Favoriten hinzufügen", // de_de
        "Ajouter aux favoris",     // fr_fr
        "Añadir a favoritos",      // es_es
        "Adicionar aos favoritos", // pt_br
        "Добавить в избранное",    // ru_ru
        "Favorilere ekle",         // tr_tr
        "Dodaj do ulubionych",     // pl_pl
        "Add to favorites",        // en_us
    ];

    pub fn remove_from_favorites() -> &'static str {
        pick(&TABLE_REMOVE_FROM_FAVORITES, active())
    }

    pub fn remove_from_favorites_in(lang: Lang) -> &'static str {
        pick(&TABLE_REMOVE_FROM_FAVORITES, lang)
    }

    static TABLE_REMOVE_FROM_FAVORITES: [&str; Lang::COUNT] = [
        "从收藏夹中移除",          // zh_cn
        "從我的最愛移除",          // zh_tw
        "お気に入りから削除",      // ja_jp
        "즐겨찾기에서 제거",       // ko_kr
        "Aus Favoriten entfernen", // de_de
        "Retirer des favoris",     // fr_fr
        "Quitar de favoritos",     // es_es
        "Remover dos favoritos",   // pt_br
        "Убрать из избранного",    // ru_ru
        "Favorilerden kaldır",     // tr_tr
        "Usuń z ulubionych",       // pl_pl
        "Remove from favorites",   // en_us
    ];

    pub fn open_instance_folder() -> &'static str {
        pick(&TABLE_OPEN_INSTANCE_FOLDER, active())
    }

    pub fn open_instance_folder_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_INSTANCE_FOLDER, lang)
    }

    static TABLE_OPEN_INSTANCE_FOLDER: [&str; Lang::COUNT] = [
        "打开实例文件夹",                   // zh_cn
        "開啟實例資料夾",                   // zh_tw
        "インスタンスのフォルダーを開く",   // ja_jp
        "인스턴스 폴더 열기",               // ko_kr
        "Instanzordner öffnen",             // de_de
        "Ouvrir le dossier de l'instance",  // fr_fr
        "Abrir la carpeta de la instancia", // es_es
        "Abrir a pasta da instância",       // pt_br
        "Открыть папку сборки",             // ru_ru
        "Örnek klasörünü aç",               // tr_tr
        "Otwórz folder instancji",          // pl_pl
        "Open instance folder",             // en_us
    ];

    pub fn repair_install() -> &'static str {
        pick(&TABLE_REPAIR_INSTALL, active())
    }

    pub fn repair_install_in(lang: Lang) -> &'static str {
        pick(&TABLE_REPAIR_INSTALL, lang)
    }

    static TABLE_REPAIR_INSTALL: [&str; Lang::COUNT] = [
        "修复安装",                // zh_cn
        "修復安裝",                // zh_tw
        "インストールを修復",      // ja_jp
        "설치 복구",               // ko_kr
        "Installation reparieren", // de_de
        "Réparer l'installation",  // fr_fr
        "Reparar la instalación",  // es_es
        "Reparar a instalação",    // pt_br
        "Восстановить установку",  // ru_ru
        "Kurulumu onar",           // tr_tr
        "Napraw instalację",       // pl_pl
        "Repair install",          // en_us
    ];

    pub fn delete_instance() -> &'static str {
        pick(&TABLE_DELETE_INSTANCE, active())
    }

    pub fn delete_instance_in(lang: Lang) -> &'static str {
        pick(&TABLE_DELETE_INSTANCE, lang)
    }

    static TABLE_DELETE_INSTANCE: [&str; Lang::COUNT] = [
        "删除实例",             // zh_cn
        "刪除實例",             // zh_tw
        "インスタンスを削除",   // ja_jp
        "인스턴스 삭제",        // ko_kr
        "Instanz löschen",      // de_de
        "Supprimer l'instance", // fr_fr
        "Eliminar instancia",   // es_es
        "Excluir instância",    // pt_br
        "Удалить сборку",       // ru_ru
        "Örneği sil",           // tr_tr
        "Usuń instancję",       // pl_pl
        "Delete instance",      // en_us
    ];
}

/// InstanceSummary strings.
pub mod instance_summary {
    use super::super::{Lang, active, pick};

    pub fn add_to_favorites() -> &'static str {
        pick(&TABLE_ADD_TO_FAVORITES, active())
    }

    pub fn add_to_favorites_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADD_TO_FAVORITES, lang)
    }

    static TABLE_ADD_TO_FAVORITES: [&str; Lang::COUNT] = [
        "添加到收藏夹",            // zh_cn
        "加入我的最愛",            // zh_tw
        "お気に入りに追加",        // ja_jp
        "즐겨찾기에 추가",         // ko_kr
        "Zu Favoriten hinzufügen", // de_de
        "Ajouter aux favoris",     // fr_fr
        "Añadir a favoritos",      // es_es
        "Adicionar aos favoritos", // pt_br
        "Добавить в избранное",    // ru_ru
        "Favorilere ekle",         // tr_tr
        "Dodaj do ulubionych",     // pl_pl
        "Add to favorites",        // en_us
    ];

    pub fn cancel() -> &'static str {
        pick(&TABLE_CANCEL, active())
    }

    pub fn cancel_in(lang: Lang) -> &'static str {
        pick(&TABLE_CANCEL, lang)
    }

    static TABLE_CANCEL: [&str; Lang::COUNT] = [
        "取消",       // zh_cn
        "取消",       // zh_tw
        "キャンセル", // ja_jp
        "취소",       // ko_kr
        "Abbrechen",  // de_de
        "Annuler",    // fr_fr
        "Cancelar",   // es_es
        "Cancelar",   // pt_br
        "Отмена",     // ru_ru
        "İptal",      // tr_tr
        "Anuluj",     // pl_pl
        "Cancel",     // en_us
    ];

    pub fn download() -> &'static str {
        pick(&TABLE_DOWNLOAD, active())
    }

    pub fn download_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOAD, lang)
    }

    static TABLE_DOWNLOAD: [&str; Lang::COUNT] = [
        "下载",          // zh_cn
        "下載",          // zh_tw
        "ダウンロード",  // ja_jp
        "다운로드",      // ko_kr
        "Herunterladen", // de_de
        "Télécharger",   // fr_fr
        "Descargar",     // es_es
        "Baixar",        // pt_br
        "Скачать",       // ru_ru
        "İndir",         // tr_tr
        "Pobierz",       // pl_pl
        "Download",      // en_us
    ];

    pub fn instance_settings() -> &'static str {
        pick(&TABLE_INSTANCE_SETTINGS, active())
    }

    pub fn instance_settings_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTANCE_SETTINGS, lang)
    }

    static TABLE_INSTANCE_SETTINGS: [&str; Lang::COUNT] = [
        "实例设置",                   // zh_cn
        "實例設定",                   // zh_tw
        "インスタンス設定",           // ja_jp
        "인스턴스 설정",              // ko_kr
        "Instanzeinstellungen",       // de_de
        "Paramètres de l'instance",   // fr_fr
        "Ajustes de la instancia",    // es_es
        "Configurações da instância", // pt_br
        "Настройки сборки",           // ru_ru
        "Örnek ayarları",             // tr_tr
        "Ustawienia instancji",       // pl_pl
        "Instance settings",          // en_us
    ];

    pub fn last_played_date() -> &'static str {
        pick(&TABLE_LAST_PLAYED_DATE, active())
    }

    pub fn last_played_date_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAST_PLAYED_DATE, lang)
    }

    static TABLE_LAST_PLAYED_DATE: [&str; Lang::COUNT] = [
        "最后运行日期",               // zh_cn
        "上次遊玩日期",               // zh_tw
        "最終プレイ日時",             // ja_jp
        "마지막 플레이 날짜",         // ko_kr
        "Zuletzt gespielt",           // de_de
        "Date de dernière partie",    // fr_fr
        "Fecha de la última partida", // es_es
        "Data da última partida",     // pt_br
        "Дата последнего запуска",    // ru_ru
        "Son oynanma tarihi",         // tr_tr
        "Data ostatniej gry",         // pl_pl
        "Last played date",           // en_us
    ];

    pub fn launch() -> &'static str {
        pick(&TABLE_LAUNCH, active())
    }

    pub fn launch_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAUNCH, lang)
    }

    static TABLE_LAUNCH: [&str; Lang::COUNT] = [
        "开始游戏",       // zh_cn
        "開始遊戲",       // zh_tw
        "ゲームを起動",   // ja_jp
        "게임 시작",      // ko_kr
        "Spiel starten",  // de_de
        "Lancer le jeu",  // fr_fr
        "Iniciar juego",  // es_es
        "Iniciar jogo",   // pt_br
        "Запустить игру", // ru_ru
        "Oyunu başlat",   // tr_tr
        "Uruchom grę",    // pl_pl
        "Launch",         // en_us
    ];

    pub fn minecraft_version() -> &'static str {
        pick(&TABLE_MINECRAFT_VERSION, active())
    }

    pub fn minecraft_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_MINECRAFT_VERSION, lang)
    }

    static TABLE_MINECRAFT_VERSION: [&str; Lang::COUNT] = [
        "Minecraft 版本",       // zh_cn
        "Minecraft 版本",       // zh_tw
        "Minecraftバージョン",  // ja_jp
        "Minecraft 버전",       // ko_kr
        "Minecraft-Version",    // de_de
        "Version de Minecraft", // fr_fr
        "Versión de Minecraft", // es_es
        "Versão do Minecraft",  // pt_br
        "Версия Minecraft",     // ru_ru
        "Minecraft sürümü",     // tr_tr
        "Wersja Minecraft",     // pl_pl
        "Minecraft version",    // en_us
    ];

    pub fn open_instance_folder() -> &'static str {
        pick(&TABLE_OPEN_INSTANCE_FOLDER, active())
    }

    pub fn open_instance_folder_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_INSTANCE_FOLDER, lang)
    }

    static TABLE_OPEN_INSTANCE_FOLDER: [&str; Lang::COUNT] = [
        "打开实例文件夹",                   // zh_cn
        "開啟實例資料夾",                   // zh_tw
        "インスタンスのフォルダーを開く",   // ja_jp
        "인스턴스 폴더 열기",               // ko_kr
        "Instanzordner öffnen",             // de_de
        "Ouvrir le dossier de l'instance",  // fr_fr
        "Abrir la carpeta de la instancia", // es_es
        "Abrir a pasta da instância",       // pt_br
        "Открыть папку сборки",             // ru_ru
        "Örnek klasörünü aç",               // tr_tr
        "Otwórz folder instancji",          // pl_pl
        "Open instance folder",             // en_us
    ];

    pub fn play_time() -> &'static str {
        pick(&TABLE_PLAY_TIME, active())
    }

    pub fn play_time_in(lang: Lang) -> &'static str {
        pick(&TABLE_PLAY_TIME, lang)
    }

    static TABLE_PLAY_TIME: [&str; Lang::COUNT] = [
        "游戏时间",        // zh_cn
        "遊玩時間",        // zh_tw
        "プレイ時間",      // ja_jp
        "플레이 시간",     // ko_kr
        "Spielzeit",       // de_de
        "Temps de jeu",    // fr_fr
        "Tiempo de juego", // es_es
        "Tempo de jogo",   // pt_br
        "Время игры",      // ru_ru
        "Oynama süresi",   // tr_tr
        "Czas gry",        // pl_pl
        "Play time",       // en_us
    ];

    pub fn remove_from_favorites() -> &'static str {
        pick(&TABLE_REMOVE_FROM_FAVORITES, active())
    }

    pub fn remove_from_favorites_in(lang: Lang) -> &'static str {
        pick(&TABLE_REMOVE_FROM_FAVORITES, lang)
    }

    static TABLE_REMOVE_FROM_FAVORITES: [&str; Lang::COUNT] = [
        "从收藏夹中移除",          // zh_cn
        "從我的最愛移除",          // zh_tw
        "お気に入りから削除",      // ja_jp
        "즐겨찾기에서 제거",       // ko_kr
        "Aus Favoriten entfernen", // de_de
        "Retirer des favoris",     // fr_fr
        "Quitar de favoritos",     // es_es
        "Remover dos favoritos",   // pt_br
        "Убрать из избранного",    // ru_ru
        "Favorilerden kaldır",     // tr_tr
        "Usuń z ulubionych",       // pl_pl
        "Remove from favorites",   // en_us
    ];

    pub fn stop() -> &'static str {
        pick(&TABLE_STOP, active())
    }

    pub fn stop_in(lang: Lang) -> &'static str {
        pick(&TABLE_STOP, lang)
    }

    static TABLE_STOP: [&str; Lang::COUNT] = [
        "停止",       // zh_cn
        "停止",       // zh_tw
        "停止",       // ja_jp
        "중지",       // ko_kr
        "Beenden",    // de_de
        "Arrêter",    // fr_fr
        "Detener",    // es_es
        "Parar",      // pt_br
        "Остановить", // ru_ru
        "Durdur",     // tr_tr
        "Zatrzymaj",  // pl_pl
        "Stop",       // en_us
    ];

    pub fn waiting() -> &'static str {
        pick(&TABLE_WAITING, active())
    }

    pub fn waiting_in(lang: Lang) -> &'static str {
        pick(&TABLE_WAITING, lang)
    }

    static TABLE_WAITING: [&str; Lang::COUNT] = [
        "排队中",     // zh_cn
        "排隊中",     // zh_tw
        "待機中",     // ja_jp
        "대기 중",    // ko_kr
        "Wartet",     // de_de
        "En attente", // fr_fr
        "En espera",  // es_es
        "Em espera",  // pt_br
        "В очереди",  // ru_ru
        "Sırada",     // tr_tr
        "W kolejce",  // pl_pl
        "Waiting",    // en_us
    ];

    pub fn no_instance_selected() -> &'static str {
        pick(&TABLE_NO_INSTANCE_SELECTED, active())
    }

    pub fn no_instance_selected_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_INSTANCE_SELECTED, lang)
    }

    static TABLE_NO_INSTANCE_SELECTED: [&str; Lang::COUNT] = [
        "no instance selected!", // zh_cn
        "no instance selected!", // zh_tw
        "no instance selected!", // ja_jp
        "no instance selected!", // ko_kr
        "no instance selected!", // de_de
        "no instance selected!", // fr_fr
        "no instance selected!", // es_es
        "no instance selected!", // pt_br
        "no instance selected!", // ru_ru
        "no instance selected!", // tr_tr
        "no instance selected!", // pl_pl
        "no instance selected!", // en_us
    ];

    pub fn version() -> &'static str {
        pick(&TABLE_VERSION, active())
    }

    pub fn version_in(lang: Lang) -> &'static str {
        pick(&TABLE_VERSION, lang)
    }

    static TABLE_VERSION: [&str; Lang::COUNT] = [
        "版本",       // zh_cn
        "版本",       // zh_tw
        "バージョン", // ja_jp
        "버전",       // ko_kr
        "Version",    // de_de
        "version",    // fr_fr
        "versión",    // es_es
        "versão",     // pt_br
        "версия",     // ru_ru
        "sürüm",      // tr_tr
        "wersja",     // pl_pl
        "version",    // en_us
    ];
}

/// InstancesList strings.
pub mod instances_list {
    use super::super::{Lang, active, pick};

    pub fn consider_creating_a_new_instance() -> &'static str {
        pick(&TABLE_CONSIDER_CREATING_A_NEW_INSTANCE, active())
    }

    pub fn consider_creating_a_new_instance_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONSIDER_CREATING_A_NEW_INSTANCE, lang)
    }

    static TABLE_CONSIDER_CREATING_A_NEW_INSTANCE: [&str; Lang::COUNT] = [
        "考虑创建一个新实例",                          // zh_cn
        "考慮建立一個新實例",                          // zh_tw
        "新しいインスタンスを作成してみましょう",      // ja_jp
        "새 인스턴스를 만들어 보세요",                 // ko_kr
        "Lege gegebenenfalls eine neue Instanz an",    // de_de
        "Envisagez de créer une nouvelle instance",    // fr_fr
        "Considera crear una nueva instancia",         // es_es
        "Considere criar uma nova instância",          // pt_br
        "Попробуйте создать новую сборку",             // ru_ru
        "Yeni bir örnek oluşturmayı düşünebilirsiniz", // tr_tr
        "Rozważ utworzenie nowej instancji",           // pl_pl
        "Consider creating a new instance",            // en_us
    ];

    pub fn no_matching_instances() -> &'static str {
        pick(&TABLE_NO_MATCHING_INSTANCES, active())
    }

    pub fn no_matching_instances_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_MATCHING_INSTANCES, lang)
    }

    static TABLE_NO_MATCHING_INSTANCES: [&str; Lang::COUNT] = [
        "没有匹配的实例",                   // zh_cn
        "沒有符合條件的實例",               // zh_tw
        "一致するインスタンスがありません", // ja_jp
        "일치하는 인스턴스가 없습니다",     // ko_kr
        "Keine passenden Instanzen",        // de_de
        "Aucune instance correspondante",   // fr_fr
        "No hay instancias que coincidan",  // es_es
        "Nenhuma instância correspondente", // pt_br
        "Нет подходящих сборок",            // ru_ru
        "Eşleşen örnek yok",                // tr_tr
        "Brak pasujących instancji",        // pl_pl
        "No matching instances",            // en_us
    ];
}

/// InstancesListToolBar strings.
pub mod instances_list_tool_bar {
    use super::super::{Lang, active, pick};

    pub fn group() -> &'static str {
        pick(&TABLE_GROUP, active())
    }

    pub fn group_in(lang: Lang) -> &'static str {
        pick(&TABLE_GROUP, lang)
    }

    static TABLE_GROUP: [&str; Lang::COUNT] = [
        "分组",       // zh_cn
        "分組",       // zh_tw
        "グループ",   // ja_jp
        "그룹화",     // ko_kr
        "Gruppieren", // de_de
        "Grouper",    // fr_fr
        "Agrupar",    // es_es
        "Agrupar",    // pt_br
        "Группа",     // ru_ru
        "Grupla",     // tr_tr
        "Grupuj",     // pl_pl
        "Group",      // en_us
    ];

    pub fn last_played() -> &'static str {
        pick(&TABLE_LAST_PLAYED, active())
    }

    pub fn last_played_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAST_PLAYED, lang)
    }

    static TABLE_LAST_PLAYED: [&str; Lang::COUNT] = [
        "最后运行",         // zh_cn
        "上次遊玩",         // zh_tw
        "最終プレイ",       // ja_jp
        "마지막 플레이",    // ko_kr
        "Zuletzt gespielt", // de_de
        "Dernière partie",  // fr_fr
        "Última partida",   // es_es
        "Última partida",   // pt_br
        "Последний запуск", // ru_ru
        "Son oynanma",      // tr_tr
        "Ostatnio grano",   // pl_pl
        "Last played",      // en_us
    ];

    pub fn mod_loader() -> &'static str {
        pick(&TABLE_MOD_ITEMLOADER, active())
    }

    pub fn mod_loader_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMLOADER, lang)
    }

    static TABLE_MOD_ITEMLOADER: [&str; Lang::COUNT] = [
        "模组加载器",       // zh_cn
        "模組載入器",       // zh_tw
        "Modローダー",      // ja_jp
        "모드 로더",        // ko_kr
        "Mod-Loader",       // de_de
        "Loader de mods",   // fr_fr
        "Cargador de mods", // es_es
        "Loader de mods",   // pt_br
        "Загрузчик модов",  // ru_ru
        "Mod yükleyici",    // tr_tr
        "Loader modów",     // pl_pl
        "Mod loader",       // en_us
    ];

    pub fn name() -> &'static str {
        pick(&TABLE_NAME, active())
    }

    pub fn name_in(lang: Lang) -> &'static str {
        pick(&TABLE_NAME, lang)
    }

    static TABLE_NAME: [&str; Lang::COUNT] = [
        "名称",     // zh_cn
        "名稱",     // zh_tw
        "名前",     // ja_jp
        "이름",     // ko_kr
        "Name",     // de_de
        "Nom",      // fr_fr
        "Nombre",   // es_es
        "Nome",     // pt_br
        "Название", // ru_ru
        "Ad",       // tr_tr
        "Nazwa",    // pl_pl
        "Name",     // en_us
    ];

    pub fn play_time() -> &'static str {
        pick(&TABLE_PLAY_TIME, active())
    }

    pub fn play_time_in(lang: Lang) -> &'static str {
        pick(&TABLE_PLAY_TIME, lang)
    }

    static TABLE_PLAY_TIME: [&str; Lang::COUNT] = [
        "游玩时间",        // zh_cn
        "遊玩時間",        // zh_tw
        "プレイ時間",      // ja_jp
        "플레이 시간",     // ko_kr
        "Spielzeit",       // de_de
        "Temps de jeu",    // fr_fr
        "Tiempo de juego", // es_es
        "Tempo de jogo",   // pt_br
        "Время игры",      // ru_ru
        "Oynama süresi",   // tr_tr
        "Czas gry",        // pl_pl
        "Play time",       // en_us
    ];

    pub fn search() -> &'static str {
        pick(&TABLE_SEARCH, active())
    }

    pub fn search_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH, lang)
    }

    static TABLE_SEARCH: [&str; Lang::COUNT] = [
        "搜索...",       // zh_cn
        "搜尋...",       // zh_tw
        "検索...",       // ja_jp
        "검색...",       // ko_kr
        "Suchen...",     // de_de
        "Rechercher...", // fr_fr
        "Buscar...",     // es_es
        "Pesquisar...",  // pt_br
        "Поиск...",      // ru_ru
        "Ara...",        // tr_tr
        "Szukaj...",     // pl_pl
        "Search...",     // en_us
    ];

    pub fn sort() -> &'static str {
        pick(&TABLE_SORT, active())
    }

    pub fn sort_in(lang: Lang) -> &'static str {
        pick(&TABLE_SORT, lang)
    }

    static TABLE_SORT: [&str; Lang::COUNT] = [
        "排序",       // zh_cn
        "排序",       // zh_tw
        "並べ替え",   // ja_jp
        "정렬",       // ko_kr
        "Sortieren",  // de_de
        "Trier",      // fr_fr
        "Ordenar",    // es_es
        "Ordenar",    // pt_br
        "Сортировка", // ru_ru
        "Sırala",     // tr_tr
        "Sortuj",     // pl_pl
        "Sort",       // en_us
    ];

    pub fn ungrouped() -> &'static str {
        pick(&TABLE_UNGROUPED, active())
    }

    pub fn ungrouped_in(lang: Lang) -> &'static str {
        pick(&TABLE_UNGROUPED, lang)
    }

    static TABLE_UNGROUPED: [&str; Lang::COUNT] = [
        "未分组",       // zh_cn
        "未分組",       // zh_tw
        "グループなし", // ja_jp
        "그룹 없음",    // ko_kr
        "Ohne Gruppe",  // de_de
        "Sans groupe",  // fr_fr
        "Sin agrupar",  // es_es
        "Sem grupo",    // pt_br
        "Без группы",   // ru_ru
        "Gruplanmamış", // tr_tr
        "Bez grupy",    // pl_pl
        "Ungrouped",    // en_us
    ];

    pub fn version() -> &'static str {
        pick(&TABLE_VERSION, active())
    }

    pub fn version_in(lang: Lang) -> &'static str {
        pick(&TABLE_VERSION, lang)
    }

    static TABLE_VERSION: [&str; Lang::COUNT] = [
        "版本",       // zh_cn
        "版本",       // zh_tw
        "バージョン", // ja_jp
        "버전",       // ko_kr
        "Version",    // de_de
        "Version",    // fr_fr
        "Versión",    // es_es
        "Versão",     // pt_br
        "Версия",     // ru_ru
        "Sürüm",      // tr_tr
        "Wersja",     // pl_pl
        "Version",    // en_us
    ];
}

/// JavaRuntimeList strings.
pub mod java_runtime_list {
    use super::super::{Lang, active, pick};

    pub fn after_enabling_prefer_mojang_provided_java_runtime_conic_launcher_will_automatically_download_the_required_java_from_mojang_servers()
    -> &'static str {
        pick(&TABLE_AFTER_ENABLING_PREFER_MOJANG_PROVIDED_JAVA_RUNTIME_CONIC_LAUNCHER_WILL_AUTOMATICALLY_DOWNLOAD_THE_REQUIRED_JAVA_FROM_MOJANG_SERVERS, active())
    }

    pub fn after_enabling_prefer_mojang_provided_java_runtime_conic_launcher_will_automatically_download_the_required_java_from_mojang_servers_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_AFTER_ENABLING_PREFER_MOJANG_PROVIDED_JAVA_RUNTIME_CONIC_LAUNCHER_WILL_AUTOMATICALLY_DOWNLOAD_THE_REQUIRED_JAVA_FROM_MOJANG_SERVERS, lang)
    }

    static TABLE_AFTER_ENABLING_PREFER_MOJANG_PROVIDED_JAVA_RUNTIME_CONIC_LAUNCHER_WILL_AUTOMATICALLY_DOWNLOAD_THE_REQUIRED_JAVA_FROM_MOJANG_SERVERS: [&str; Lang::COUNT] = [
        "开启「优先使用 Mojang 提供的 Java 运行环境」后，Conic Launcher 会自动从 Mojang 服务器下载所需的 Java 运行环境", // zh_cn
        "開啟「優先使用 Mojang 提供的 Java 執行環境」後，Conic Launcher 會自動從 Mojang 伺服器下載所需的 Java 執行環境", // zh_tw
        "「Mojang提供のJavaランタイムを優先」を有効にすると、Conic Launcher が必要なJavaをMojangのサーバーから自動的にダウンロードします", // ja_jp
        "\"Mojang 제공 Java 런타임 우선 사용\"을 활성화하면 Conic Launcher가 Mojang 서버에서 필요한 Java를 자동으로 다운로드합니다", // ko_kr
        "Nach dem Aktivieren von „Bevorzugt von Mojang bereitgestellte Java-Laufzeitumgebung“ lädt Conic Launcher das benötigte Java automatisch von den Mojang-Servern herunter", // de_de
        "Après avoir activé « Préférer le runtime Java fourni par Mojang », Conic Launcher téléchargera automatiquement le Java requis depuis les serveurs de Mojang", // fr_fr
        "Tras activar «Instalar automáticamente el runtime de Java», Conic Launcher descargará automáticamente el Java necesario de los servidores de Mojang", // es_es
        "Após ativar \"Runtime do Java fornecido pela Mojang\", o Conic Launcher baixará automaticamente o Java necessário dos servidores da Mojang", // pt_br
        "После включения «Предпочитать среду Java от Mojang» Conic Launcher автоматически загрузит необходимую Java с серверов Mojang", // ru_ru
        "\"Mojang tarafından sağlanan Java çalışma ortamını tercih et\" seçeneği etkinleştirildikten sonra Conic Launcher, gerekli Java'yı Mojang sunucularından otomatik olarak indirecektir", // tr_tr
        "Po włączeniu opcji „Automatyczna instalacja środowiska Java” Conic Launcher automatycznie pobierze wymaganą wersję Java z serwerów Mojang", // pl_pl
        "After enabling \"Prefer Mojang-provided Java runtime\", Conic Launcher will automatically download the required Java from Mojang servers", // en_us
    ];

    pub fn no_installed_java_runtimes_detected() -> &'static str {
        pick(&TABLE_NO_INSTALLED_JAVA_RUNTIMES_DETECTED, active())
    }

    pub fn no_installed_java_runtimes_detected_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_INSTALLED_JAVA_RUNTIMES_DETECTED, lang)
    }

    static TABLE_NO_INSTALLED_JAVA_RUNTIMES_DETECTED: [&str; Lang::COUNT] = [
        "未检测到已安装的 Java 运行环境",                         // zh_cn
        "未偵測到已安裝的 Java 執行環境",                         // zh_tw
        "インストール済みのJavaランタイムが検出されませんでした", // ja_jp
        "설치된 Java 런타임을 감지하지 못했습니다",               // ko_kr
        "Keine installierten Java-Laufzeitumgebungen gefunden",   // de_de
        "Aucun runtime Java installé détecté",                    // fr_fr
        "No se han detectado runtimes de Java instalados",        // es_es
        "Nenhum runtime do Java instalado detectado",             // pt_br
        "Установленные среды Java не обнаружены",                 // ru_ru
        "Kurulu Java çalışma ortamı bulunamadı",                  // tr_tr
        "Nie wykryto zainstalowanych środowisk Java",             // pl_pl
        "No installed Java runtimes detected",                    // en_us
    ];

    pub fn scan_failed() -> &'static str {
        pick(&TABLE_SCAN_FAILED, active())
    }

    pub fn scan_failed_in(lang: Lang) -> &'static str {
        pick(&TABLE_SCAN_FAILED, lang)
    }

    static TABLE_SCAN_FAILED: [&str; Lang::COUNT] = [
        "扫描失败",                    // zh_cn
        "掃描失敗",                    // zh_tw
        "スキャンに失敗しました",      // ja_jp
        "확인 실패",                   // ko_kr
        "Suche fehlgeschlagen",        // de_de
        "Échec de la recherche",       // fr_fr
        "Error al buscar",             // es_es
        "Falha na verificação",        // pt_br
        "Не удалось выполнить поиск",  // ru_ru
        "Tarama başarısız oldu",       // tr_tr
        "Skanowanie nie powiodło się", // pl_pl
        "Scan failed",                 // en_us
    ];
}

/// QuickJoinPanel strings.
pub mod quick_join_panel {
    use super::super::{Lang, active, pick};

    pub fn no_servers_yet() -> &'static str {
        pick(&TABLE_NO_SERVERS_YET, active())
    }

    pub fn no_servers_yet_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_SERVERS_YET, lang)
    }

    static TABLE_NO_SERVERS_YET: [&str; Lang::COUNT] = [
        "还没有服务器",                 // zh_cn
        "尚無伺服器",                   // zh_tw
        "サーバーがまだありません",     // ja_jp
        "아직 서버가 없습니다",         // ko_kr
        "Noch keine Server",            // de_de
        "Aucun serveur pour l'instant", // fr_fr
        "Aún no hay servidores",        // es_es
        "Nenhum servidor ainda",        // pt_br
        "Серверов пока нет",            // ru_ru
        "Henüz sunucu yok",             // tr_tr
        "Brak serwerów",                // pl_pl
        "No servers yet",               // en_us
    ];

    pub fn no_worlds_yet() -> &'static str {
        pick(&TABLE_NO_WORLDS_YET, active())
    }

    pub fn no_worlds_yet_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_WORLDS_YET, lang)
    }

    static TABLE_NO_WORLDS_YET: [&str; Lang::COUNT] = [
        "还没有存档",                 // zh_cn
        "尚無存檔",                   // zh_tw
        "ワールドがまだありません",   // ja_jp
        "아직 월드가 없습니다",       // ko_kr
        "Noch keine Welten",          // de_de
        "Aucun monde pour l'instant", // fr_fr
        "Aún no hay mundos",          // es_es
        "Nenhum mundo ainda",         // pt_br
        "Миров пока нет",             // ru_ru
        "Henüz dünya yok",            // tr_tr
        "Brak światów",               // pl_pl
        "No worlds yet",              // en_us
    ];

    pub fn quick_join_is_not_available_for_this_version() -> &'static str {
        pick(
            &TABLE_QUICK_JOIN_IS_NOT_AVAILABLE_FOR_THIS_VERSION,
            active(),
        )
    }

    pub fn quick_join_is_not_available_for_this_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_QUICK_JOIN_IS_NOT_AVAILABLE_FOR_THIS_VERSION, lang)
    }

    static TABLE_QUICK_JOIN_IS_NOT_AVAILABLE_FOR_THIS_VERSION: [&str; Lang::COUNT] = [
        "当前版本不支持快速加入",                                      // zh_cn
        "目前版本不支援快速加入",                                      // zh_tw
        "このバージョンではクイック参加を利用できません",              // ja_jp
        "이 버전에서는 빠른 참가를 사용할 수 없습니다",                // ko_kr
        "Schnellbeitritt ist für diese Version nicht verfügbar",       // de_de
        "La connexion rapide n'est pas disponible pour cette version", // fr_fr
        "El acceso rápido no está disponible para esta versión",       // es_es
        "A entrada rápida não está disponível para esta versão",       // pt_br
        "Быстрый вход недоступен в этой версии",                       // ru_ru
        "Bu sürümde hızlı katılma kullanılamaz",                       // tr_tr
        "Szybkie dołączanie nie jest dostępne w tej wersji",           // pl_pl
        "Quick join is not available for this version",                // en_us
    ];

    pub fn recent_servers() -> &'static str {
        pick(&TABLE_RECENT_SERVERS, active())
    }

    pub fn recent_servers_in(lang: Lang) -> &'static str {
        pick(&TABLE_RECENT_SERVERS, lang)
    }

    static TABLE_RECENT_SERVERS: [&str; Lang::COUNT] = [
        "最近游玩的服务器",         // zh_cn
        "最近遊玩的伺服器",         // zh_tw
        "最近プレイしたサーバー",   // ja_jp
        "최근 플레이한 서버",       // ko_kr
        "Zuletzt gespielte Server", // de_de
        "Serveurs récents",         // fr_fr
        "Servidores recientes",     // es_es
        "Servidores recentes",      // pt_br
        "Недавние серверы",         // ru_ru
        "Son oynanan sunucular",    // tr_tr
        "Ostatnio grane serwery",   // pl_pl
        "Recent servers",           // en_us
    ];

    pub fn recent_worlds() -> &'static str {
        pick(&TABLE_RECENT_WORLDS, active())
    }

    pub fn recent_worlds_in(lang: Lang) -> &'static str {
        pick(&TABLE_RECENT_WORLDS, lang)
    }

    static TABLE_RECENT_WORLDS: [&str; Lang::COUNT] = [
        "最近游玩的存档",           // zh_cn
        "最近遊玩的存檔",           // zh_tw
        "最近プレイしたワールド",   // ja_jp
        "최근 플레이한 월드",       // ko_kr
        "Zuletzt gespielte Welten", // de_de
        "Mondes récents",           // fr_fr
        "Mundos recientes",         // es_es
        "Mundos recentes",          // pt_br
        "Недавние миры",            // ru_ru
        "Son oynanan dünyalar",     // tr_tr
        "Ostatnio grane światy",    // pl_pl
        "Recent worlds",            // en_us
    ];
}
/// InstanceListDropdown strings.
pub mod instance_list_dropdown {
    use super::super::{Lang, active, pick};

    pub fn sort() -> &'static str {
        pick(&TABLE_SORT, active())
    }

    pub fn sort_in(lang: Lang) -> &'static str {
        pick(&TABLE_SORT, lang)
    }

    static TABLE_SORT: [&str; Lang::COUNT] = [
        "排序",       // zh_cn
        "排序",       // zh_tw
        "並べ替え",   // ja_jp
        "정렬",       // ko_kr
        "Sortieren",  // de_de
        "Trier",      // fr_fr
        "Ordenar",    // es_es
        "Ordenar",    // pt_br
        "Сортировка", // ru_ru
        "Sırala",     // tr_tr
        "Sortuj",     // pl_pl
        "Sort",       // en_us
    ];

    pub fn group() -> &'static str {
        pick(&TABLE_GROUP, active())
    }

    pub fn group_in(lang: Lang) -> &'static str {
        pick(&TABLE_GROUP, lang)
    }

    static TABLE_GROUP: [&str; Lang::COUNT] = [
        "分组",       // zh_cn
        "分組",       // zh_tw
        "グループ",   // ja_jp
        "그룹화",     // ko_kr
        "Gruppieren", // de_de
        "Grouper",    // fr_fr
        "Agrupar",    // es_es
        "Agrupar",    // pt_br
        "Группа",     // ru_ru
        "Grupla",     // tr_tr
        "Grupuj",     // pl_pl
        "Group",      // en_us
    ];

    pub fn name() -> &'static str {
        pick(&TABLE_NAME, active())
    }

    pub fn name_in(lang: Lang) -> &'static str {
        pick(&TABLE_NAME, lang)
    }

    static TABLE_NAME: [&str; Lang::COUNT] = [
        "名称",     // zh_cn
        "名稱",     // zh_tw
        "名前",     // ja_jp
        "이름",     // ko_kr
        "Name",     // de_de
        "Nom",      // fr_fr
        "Nombre",   // es_es
        "Nome",     // pt_br
        "Название", // ru_ru
        "Ad",       // tr_tr
        "Nazwa",    // pl_pl
        "Name",     // en_us
    ];

    pub fn version() -> &'static str {
        pick(&TABLE_VERSION, active())
    }

    pub fn version_in(lang: Lang) -> &'static str {
        pick(&TABLE_VERSION, lang)
    }

    static TABLE_VERSION: [&str; Lang::COUNT] = [
        "版本",       // zh_cn
        "版本",       // zh_tw
        "バージョン", // ja_jp
        "버전",       // ko_kr
        "Version",    // de_de
        "Version",    // fr_fr
        "Versión",    // es_es
        "Versão",     // pt_br
        "Версия",     // ru_ru
        "Sürüm",      // tr_tr
        "Wersja",     // pl_pl
        "Version",    // en_us
    ];
    pub fn play_time() -> &'static str {
        pick(&TABLE_PLAY_TIME, active())
    }

    pub fn play_time_in(lang: Lang) -> &'static str {
        pick(&TABLE_PLAY_TIME, lang)
    }

    static TABLE_PLAY_TIME: [&str; Lang::COUNT] = [
        "游玩时间",        // zh_cn
        "遊玩時間",        // zh_tw
        "プレイ時間",      // ja_jp
        "플레이 시간",     // ko_kr
        "Spielzeit",       // de_de
        "Temps de jeu",    // fr_fr
        "Tiempo de juego", // es_es
        "Tempo de jogo",   // pt_br
        "Время игры",      // ru_ru
        "Oynama süresi",   // tr_tr
        "Czas gry",        // pl_pl
        "Play time",       // en_us
    ];

    pub fn last_played() -> &'static str {
        pick(&TABLE_LAST_PLAYED, active())
    }

    pub fn last_played_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAST_PLAYED, lang)
    }

    static TABLE_LAST_PLAYED: [&str; Lang::COUNT] = [
        "最后运行",         // zh_cn
        "上次遊玩",         // zh_tw
        "最終プレイ",       // ja_jp
        "마지막 플레이",    // ko_kr
        "Zuletzt gespielt", // de_de
        "Dernière partie",  // fr_fr
        "Última partida",   // es_es
        "Última partida",   // pt_br
        "Последний запуск", // ru_ru
        "Son oynanma",      // tr_tr
        "Ostatnio grano",   // pl_pl
        "Last played",      // en_us
    ];

    pub fn ungrouped() -> &'static str {
        pick(&TABLE_UNGROUPED, active())
    }

    pub fn ungrouped_in(lang: Lang) -> &'static str {
        pick(&TABLE_UNGROUPED, lang)
    }

    static TABLE_UNGROUPED: [&str; Lang::COUNT] = [
        "未分组",       // zh_cn
        "未分組",       // zh_tw
        "グループなし", // ja_jp
        "그룹 없음",    // ko_kr
        "Ohne Gruppe",  // de_de
        "Sans groupe",  // fr_fr
        "Sin agrupar",  // es_es
        "Sem grupo",    // pt_br
        "Без группы",   // ru_ru
        "Gruplanmamış", // tr_tr
        "Bez grupy",    // pl_pl
        "Ungrouped",    // en_us
    ];

    pub fn mod_loader() -> &'static str {
        pick(&TABLE_MOD_ITEMLOADER, active())
    }

    pub fn mod_loader_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMLOADER, lang)
    }

    static TABLE_MOD_ITEMLOADER: [&str; Lang::COUNT] = [
        "模组加载器",       // zh_cn
        "模組載入器",       // zh_tw
        "Modローダー",      // ja_jp
        "모드 로더",        // ko_kr
        "Mod-Loader",       // de_de
        "Loader de mods",   // fr_fr
        "Cargador de mods", // es_es
        "Loader de mods",   // pt_br
        "Загрузчик модов",  // ru_ru
        "Mod yükleyici",    // tr_tr
        "Loader modów",     // pl_pl
        "Mod loader",       // en_us
    ];
}

/// InstanceCard strings.
pub mod instance_card {
    use super::super::{Lang, active, pick};

    pub fn play_time_label() -> &'static str {
        pick(&TABLE_PLAY_TIME_LABEL, active())
    }

    pub fn play_time_label_in(lang: Lang) -> &'static str {
        pick(&TABLE_PLAY_TIME_LABEL, lang)
    }

    static TABLE_PLAY_TIME_LABEL: [&str; Lang::COUNT] = [
        "游戏时间：",        // zh_cn
        "遊戲時間：",        // zh_tw
        "プレイ時間：",      // ja_jp
        "플레이 시간:",      // ko_kr
        "Spielzeit: ",       // de_de
        "Temps de jeu : ",   // fr_fr
        "Tiempo de juego: ", // es_es
        "Tempo de jogo: ",   // pt_br
        "Время игры: ",      // ru_ru
        "Oynama süresi: ",   // tr_tr
        "Czas gry: ",        // pl_pl
        "Play time: ",       // en_us
    ];
}
