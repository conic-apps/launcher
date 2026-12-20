// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The create-instance dialog

/// CreateInstance strings.
pub mod create_instance {
    use super::super::{Lang, active, pick};

    pub fn click_to_select_a_mod_loader_version() -> &'static str {
        pick(&TABLE_CLICK_TO_SELECT_A_MOD_LOADER_VERSION, active())
    }

    pub fn click_to_select_a_mod_loader_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLICK_TO_SELECT_A_MOD_LOADER_VERSION, lang)
    }

    static TABLE_CLICK_TO_SELECT_A_MOD_LOADER_VERSION: [&str; Lang::COUNT] = [
        "点击以选择模组加载器版本",                             // zh_cn
        "點擊以選擇模組載入器版本",                             // zh_tw
        "クリックしてローダーのバージョンを選択",               // ja_jp
        "클릭하여 모드 로더 버전 선택",                         // ko_kr
        "Klicken, um eine Mod-Loader-Version zu wählen",        // de_de
        "Cliquez pour choisir une version du mod loader",       // fr_fr
        "Haz clic para seleccionar una versión del mod loader", // es_es
        "Clique para selecionar uma versão do mod loader",      // pt_br
        "Нажмите, чтобы выбрать версию мод-лоадера",            // ru_ru
        "Mod yükleyici sürümü seçmek için tıklayın",            // tr_tr
        "Kliknij, aby wybrać wersję mod loadera",               // pl_pl
        "Click to select a mod loader version",                 // en_us
    ];

    pub fn create_instance() -> &'static str {
        pick(&TABLE_CREATE_INSTANCE, active())
    }

    pub fn create_instance_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATE_INSTANCE, lang)
    }

    static TABLE_CREATE_INSTANCE: [&str; Lang::COUNT] = [
        "创建实例",           // zh_cn
        "建立實例",           // zh_tw
        "インスタンスを作成", // ja_jp
        "인스턴스 생성",      // ko_kr
        "Instanz erstellen",  // de_de
        "Créer l'instance",   // fr_fr
        "Crear instancia",    // es_es
        "Criar instância",    // pt_br
        "Создать экземпляр",  // ru_ru
        "Örnek oluştur",      // tr_tr
        "Utwórz instancję",   // pl_pl
        "Create instance",    // en_us
    ];

    pub fn create_new_instance() -> &'static str {
        pick(&TABLE_CREATE_NEW_INSTANCE, active())
    }

    pub fn create_new_instance_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATE_NEW_INSTANCE, lang)
    }

    static TABLE_CREATE_NEW_INSTANCE: [&str; Lang::COUNT] = [
        "创建新实例",                  // zh_cn
        "建立新實例",                  // zh_tw
        "新規インスタンスを作成",      // ja_jp
        "새 인스턴스 생성",            // ko_kr
        "Neue Instanz erstellen",      // de_de
        "Créer une nouvelle instance", // fr_fr
        "Crear nueva instancia",       // es_es
        "Criar nova instância",        // pt_br
        "Создать экземпляр",           // ru_ru
        "Yeni örnek oluştur",          // tr_tr
        "Utwórz nową instancję",       // pl_pl
        "Create new instance",         // en_us
    ];

    pub fn creating() -> &'static str {
        pick(&TABLE_CREATING, active())
    }

    pub fn creating_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATING, lang)
    }

    static TABLE_CREATING: [&str; Lang::COUNT] = [
        "正在创建...",          // zh_cn
        "正在建立...",          // zh_tw
        "作成中...",            // ja_jp
        "생성 중...",           // ko_kr
        "Wird erstellt...",     // de_de
        "Création en cours...", // fr_fr
        "Creando...",           // es_es
        "Criando...",           // pt_br
        "Создание...",          // ru_ru
        "Oluşturuluyor...",     // tr_tr
        "Tworzenie...",         // pl_pl
        "Creating...",          // en_us
    ];

    pub fn images() -> &'static str {
        pick(&TABLE_IMAGES, active())
    }

    pub fn images_in(lang: Lang) -> &'static str {
        pick(&TABLE_IMAGES, lang)
    }

    static TABLE_IMAGES: [&str; Lang::COUNT] = [
        "图片",        // zh_cn
        "圖片",        // zh_tw
        "画像",        // ja_jp
        "이미지",      // ko_kr
        "Bilder",      // de_de
        "Images",      // fr_fr
        "Imágenes",    // es_es
        "Imagens",     // pt_br
        "Изображения", // ru_ru
        "Görüntüler",  // tr_tr
        "Obrazy",      // pl_pl
        "Images",      // en_us
    ];

    pub fn loader_version() -> &'static str {
        pick(&TABLE_LOADER_VERSION, active())
    }

    pub fn loader_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_LOADER_VERSION, lang)
    }

    static TABLE_LOADER_VERSION: [&str; Lang::COUNT] = [
        "加载器版本",           // zh_cn
        "載入器版本",           // zh_tw
        "ローダーのバージョン", // ja_jp
        "로더 버전",            // ko_kr
        "Loader-Version",       // de_de
        "Version du loader",    // fr_fr
        "Versión del loader",   // es_es
        "Versão do loader",     // pt_br
        "Версия лоадера",       // ru_ru
        "Yükleyici sürümü",     // tr_tr
        "Wersja loadera",       // pl_pl
        "Loader version",       // en_us
    ];

    pub fn mod_loader() -> &'static str {
        pick(&TABLE_MOD_ITEMLOADER, active())
    }

    pub fn mod_loader_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMLOADER, lang)
    }

    static TABLE_MOD_ITEMLOADER: [&str; Lang::COUNT] = [
        "模组加载器",     // zh_cn
        "模組載入器",     // zh_tw
        "モッドローダー", // ja_jp
        "모드 로더",      // ko_kr
        "Mod-Loader",     // de_de
        "Mod loader",     // fr_fr
        "Mod loader",     // es_es
        "Mod loader",     // pt_br
        "Мод-лоадер",     // ru_ru
        "Mod yükleyici",  // tr_tr
        "Mod loader",     // pl_pl
        "Mod loader",     // en_us
    ];

    pub fn none() -> &'static str {
        pick(&TABLE_NONE, active())
    }

    pub fn none_in(lang: Lang) -> &'static str {
        pick(&TABLE_NONE, lang)
    }

    static TABLE_NONE: [&str; Lang::COUNT] = [
        "无",      // zh_cn
        "無",      // zh_tw
        "なし",    // ja_jp
        "없음",    // ko_kr
        "Keiner",  // de_de
        "Aucun",   // fr_fr
        "Ninguno", // es_es
        "Nenhum",  // pt_br
        "Нет",     // ru_ru
        "Yok",     // tr_tr
        "Brak",    // pl_pl
        "None",    // en_us
    ];

    pub fn remove_image() -> &'static str {
        pick(&TABLE_REMOVE_IMAGE, active())
    }

    pub fn remove_image_in(lang: Lang) -> &'static str {
        pick(&TABLE_REMOVE_IMAGE, lang)
    }

    static TABLE_REMOVE_IMAGE: [&str; Lang::COUNT] = [
        "移除图像",            // zh_cn
        "移除圖片",            // zh_tw
        "画像を削除",          // ja_jp
        "이미지 제거",         // ko_kr
        "Bild entfernen",      // de_de
        "Supprimer l'image",   // fr_fr
        "Eliminar imagen",     // es_es
        "Remover imagem",      // pt_br
        "Удалить изображение", // ru_ru
        "Resmi kaldır",        // tr_tr
        "Usuń obraz",          // pl_pl
        "Remove image",        // en_us
    ];

    pub fn select_minecraft_version() -> &'static str {
        pick(&TABLE_SELECT_MINECRAFT_VERSION, active())
    }

    pub fn select_minecraft_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_SELECT_MINECRAFT_VERSION, lang)
    }

    static TABLE_SELECT_MINECRAFT_VERSION: [&str; Lang::COUNT] = [
        "选择 Minecraft 版本",              // zh_cn
        "選擇 Minecraft 版本",              // zh_tw
        "Minecraft のバージョンを選択",     // ja_jp
        "Minecraft 버전 선택",              // ko_kr
        "Minecraft-Version wählen",         // de_de
        "Choisir une version de Minecraft", // fr_fr
        "Seleccionar versión de Minecraft", // es_es
        "Selecionar versão do Minecraft",   // pt_br
        "Выберите версию Minecraft",        // ru_ru
        "Minecraft sürümü seç",             // tr_tr
        "Wybierz wersję Minecraft",         // pl_pl
        "Select Minecraft version",         // en_us
    ];

    pub fn select_a_minecraft_version_first() -> &'static str {
        pick(&TABLE_SELECT_A_MINECRAFT_VERSION_FIRST, active())
    }

    pub fn select_a_minecraft_version_first_in(lang: Lang) -> &'static str {
        pick(&TABLE_SELECT_A_MINECRAFT_VERSION_FIRST, lang)
    }

    static TABLE_SELECT_A_MINECRAFT_VERSION_FIRST: [&str; Lang::COUNT] = [
        "请先选择 Minecraft 版本",                       // zh_cn
        "請先選擇 Minecraft 版本",                       // zh_tw
        "先に Minecraft のバージョンを選択してください", // ja_jp
        "먼저 Minecraft 버전을 선택하세요",              // ko_kr
        "Bitte zuerst eine Minecraft-Version wählen",    // de_de
        "Choisissez d'abord une version de Minecraft",   // fr_fr
        "Primero selecciona una versión de Minecraft",   // es_es
        "Primeiro selecione uma versão do Minecraft",    // pt_br
        "Сначала выберите версию Minecraft",             // ru_ru
        "Önce bir Minecraft sürümü seçin",               // tr_tr
        "Najpierw wybierz wersję Minecraft",             // pl_pl
        "Select a Minecraft version first",              // en_us
    ];

    pub fn select_mod_loader() -> &'static str {
        pick(&TABLE_SELECT_MOD_LOADER, active())
    }

    pub fn select_mod_loader_in(lang: Lang) -> &'static str {
        pick(&TABLE_SELECT_MOD_LOADER, lang)
    }

    static TABLE_SELECT_MOD_LOADER: [&str; Lang::COUNT] = [
        "选择模组加载器",         // zh_cn
        "選擇模組載入器",         // zh_tw
        "モッドローダーを選択",   // ja_jp
        "모드 로더 선택",         // ko_kr
        "Mod-Loader wählen",      // de_de
        "Choisir un mod loader",  // fr_fr
        "Seleccionar mod loader", // es_es
        "Selecionar mod loader",  // pt_br
        "Выберите мод-лоадер",    // ru_ru
        "Mod yükleyici seç",      // tr_tr
        "Wybierz mod loader",     // pl_pl
        "Select mod loader",      // en_us
    ];

    pub fn selected() -> &'static str {
        pick(&TABLE_SELECTED, active())
    }

    pub fn selected_in(lang: Lang) -> &'static str {
        pick(&TABLE_SELECTED, lang)
    }

    static TABLE_SELECTED: [&str; Lang::COUNT] = [
        "已选择 {}",                 // zh_cn
        "已選擇 {}",                 // zh_tw
        "{} を選択中",               // ja_jp
        "{} 선택됨",                 // ko_kr
        "{} ausgewählt",             // de_de
        "Version sélectionnée : {}", // fr_fr
        "Seleccionada {}",           // es_es
        "Selecionada: {}",           // pt_br
        "Выбрано: {}",               // ru_ru
        "{} seçildi",                // tr_tr
        "Wybrano {}",                // pl_pl
        "Selected {}",               // en_us
    ];

    pub fn set_background_image() -> &'static str {
        pick(&TABLE_SET_BACKGROUND_IMAGE, active())
    }

    pub fn set_background_image_in(lang: Lang) -> &'static str {
        pick(&TABLE_SET_BACKGROUND_IMAGE, lang)
    }

    static TABLE_SET_BACKGROUND_IMAGE: [&str; Lang::COUNT] = [
        "设置背景图像",                   // zh_cn
        "設定背景圖片",                   // zh_tw
        "背景画像を設定",                 // ja_jp
        "배경 이미지 설정",               // ko_kr
        "Hintergrundbild festlegen",      // de_de
        "Définir l'image de fond",        // fr_fr
        "Establecer imagen de fondo",     // es_es
        "Definir imagem de fundo",        // pt_br
        "Установить фоновое изображение", // ru_ru
        "Arka plan resmi ayarla",         // tr_tr
        "Ustaw obraz tła",                // pl_pl
        "Set background image",           // en_us
    ];

    pub fn unnamed_instance() -> &'static str {
        pick(&TABLE_UNNAMED_INSTANCE, active())
    }

    pub fn unnamed_instance_in(lang: Lang) -> &'static str {
        pick(&TABLE_UNNAMED_INSTANCE, lang)
    }

    static TABLE_UNNAMED_INSTANCE: [&str; Lang::COUNT] = [
        "未命名配置",             // zh_cn
        "未命名實例",             // zh_tw
        "名前のないインスタンス", // ja_jp
        "이름 없는 인스턴스",     // ko_kr
        "Unbenannte Instanz",     // de_de
        "Instance sans nom",      // fr_fr
        "Instancia sin nombre",   // es_es
        "Instância sem nome",     // pt_br
        "Экземпляр без названия", // ru_ru
        "Adlandırılmamış örnek",  // tr_tr
        "Instancja bez nazwy",    // pl_pl
        "Unnamed instance",       // en_us
    ];

    pub fn use_instance_background_as_launcher_background() -> &'static str {
        pick(
            &TABLE_USE_INSTANCE_BACKGROUND_AS_LAUNCHER_BACKGROUND,
            active(),
        )
    }

    pub fn use_instance_background_as_launcher_background_in(lang: Lang) -> &'static str {
        pick(&TABLE_USE_INSTANCE_BACKGROUND_AS_LAUNCHER_BACKGROUND, lang)
    }

    static TABLE_USE_INSTANCE_BACKGROUND_AS_LAUNCHER_BACKGROUND: [&str; Lang::COUNT] = [
        "在启动器背景使用实例背景",                              // zh_cn
        "將實例背景用作啟動器背景",                              // zh_tw
        "インスタンスの背景をランチャーの背景として使用",        // ja_jp
        "인스턴스 배경을 런처 배경으로 사용",                    // ko_kr
        "Instanzhintergrund als Launcher-Hintergrund verwenden", // de_de
        "Utiliser le fond de l'instance comme fond du lanceur",  // fr_fr
        "Usar el fondo de la instancia como fondo del launcher", // es_es
        "Usar o fundo da instância como fundo do launcher",      // pt_br
        "Использовать фон сборки как фон лаунчера",              // ru_ru
        "Örnek arka planını başlatıcı arka planı olarak kullan", // tr_tr
        "Użyj tła instancji jako tła launchera",                 // pl_pl
        "Use instance background as launcher background",        // en_us
    ];

    pub fn version_settings() -> &'static str {
        pick(&TABLE_VERSION_SETTINGS, active())
    }

    pub fn version_settings_in(lang: Lang) -> &'static str {
        pick(&TABLE_VERSION_SETTINGS, lang)
    }

    static TABLE_VERSION_SETTINGS: [&str; Lang::COUNT] = [
        "版本设置",                // zh_cn
        "版本設定",                // zh_tw
        "バージョン設定",          // ja_jp
        "버전 설정",               // ko_kr
        "Versionseinstellungen",   // de_de
        "Paramètres de version",   // fr_fr
        "Ajustes de versión",      // es_es
        "Configurações de versão", // pt_br
        "Настройки версии",        // ru_ru
        "Sürüm ayarları",          // tr_tr
        "Ustawienia wersji",       // pl_pl
        "Version settings",        // en_us
    ];
    pub fn search_versions() -> &'static str {
        pick(&TABLE_SEARCH_VERSIONS, active())
    }

    pub fn search_versions_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_VERSIONS, lang)
    }

    static TABLE_SEARCH_VERSIONS: [&str; Lang::COUNT] = [
        "搜索版本",                // zh_cn
        "搜尋版本",                // zh_tw
        "バージョンを検索",        // ja_jp
        "버전 검색",               // ko_kr
        "Versionen suchen",        // de_de
        "Rechercher des versions", // fr_fr
        "Buscar versiones",        // es_es
        "Pesquisar versões",       // pt_br
        "Поиск версий",            // ru_ru
        "Sürüm ara",               // tr_tr
        "Szukaj wersji",           // pl_pl
        "Search versions",         // en_us
    ];
}

/// MinecraftChoose strings.
pub mod minecraft_choose {
    use super::super::{Lang, active, pick};

    pub fn old_versions() -> &'static str {
        pick(&TABLE_OLD_VERSIONS, active())
    }

    pub fn old_versions_in(lang: Lang) -> &'static str {
        pick(&TABLE_OLD_VERSIONS, lang)
    }

    static TABLE_OLD_VERSIONS: [&str; Lang::COUNT] = [
        "远古版",             // zh_cn
        "遠古版",             // zh_tw
        "古いバージョン",     // ja_jp
        "이전 버전",          // ko_kr
        "Alte Versionen",     // de_de
        "Anciennes versions", // fr_fr
        "Versiones antiguas", // es_es
        "Versões antigas",    // pt_br
        "Старые версии",      // ru_ru
        "Eski sürümler",      // tr_tr
        "Stare wersje",       // pl_pl
        "Old versions",       // en_us
    ];

    pub fn releases() -> &'static str {
        pick(&TABLE_RELEASES, active())
    }

    pub fn releases_in(lang: Lang) -> &'static str {
        pick(&TABLE_RELEASES, lang)
    }

    static TABLE_RELEASES: [&str; Lang::COUNT] = [
        "正式版",               // zh_cn
        "正式版",               // zh_tw
        "リリース",             // ja_jp
        "정식 릴리스",          // ko_kr
        "Veröffentlichungen",   // de_de
        "Versions officielles", // fr_fr
        "Lanzamientos",         // es_es
        "Lançamentos",          // pt_br
        "Релизы",               // ru_ru
        "Resmi sürümler",       // tr_tr
        "Wydania",              // pl_pl
        "Releases",             // en_us
    ];

    pub fn snapshots() -> &'static str {
        pick(&TABLE_SNAPSHOTS, active())
    }

    pub fn snapshots_in(lang: Lang) -> &'static str {
        pick(&TABLE_SNAPSHOTS, lang)
    }

    static TABLE_SNAPSHOTS: [&str; Lang::COUNT] = [
        "快照版",           // zh_cn
        "快照版",           // zh_tw
        "スナップショット", // ja_jp
        "스냅샷",           // ko_kr
        "Snapshots",        // de_de
        "Instantanés",      // fr_fr
        "Snapshots",        // es_es
        "Snapshots",        // pt_br
        "Снапшоты",         // ru_ru
        "Anlık görüntüler", // tr_tr
        "Snapshoty",        // pl_pl
        "Snapshots",        // en_us
    ];

    pub fn version_category() -> &'static str {
        pick(&TABLE_VERSION_CATEGORY, active())
    }

    pub fn version_category_in(lang: Lang) -> &'static str {
        pick(&TABLE_VERSION_CATEGORY, lang)
    }

    static TABLE_VERSION_CATEGORY: [&str; Lang::COUNT] = [
        "版本分类",             // zh_cn
        "版本分類",             // zh_tw
        "バージョンの種類",     // ja_jp
        "버전 분류",            // ko_kr
        "Versionskategorie",    // de_de
        "Catégorie de version", // fr_fr
        "Categoría de versión", // es_es
        "Categoria de versão",  // pt_br
        "Категория версий",     // ru_ru
        "Sürüm kategorisi",     // tr_tr
        "Kategoria wersji",     // pl_pl
        "Version category",     // en_us
    ];

    pub fn published_on() -> &'static str {
        pick(&TABLE_PUBLISHED_ON, active())
    }

    pub fn published_on_in(lang: Lang) -> &'static str {
        pick(&TABLE_PUBLISHED_ON, lang)
    }

    static TABLE_PUBLISHED_ON: [&str; Lang::COUNT] = [
        "发布于 {}",               // zh_cn
        "發布於 {}",               // zh_tw
        "{} にリリース",           // ja_jp
        "{}에 출시",               // ko_kr
        "Veröffentlicht am {}",    // de_de
        "Publié le {}",            // fr_fr
        "Publicado el {}",         // es_es
        "Publicado em {}",         // pt_br
        "Опубликовано {}",         // ru_ru
        "{} tarihinde yayınlandı", // tr_tr
        "Opublikowano {}",         // pl_pl
        "Published on {}",         // en_us
    ];

    pub fn view_on_wiki() -> &'static str {
        pick(&TABLE_VIEW_ON_WIKI, active())
    }

    pub fn view_on_wiki_in(lang: Lang) -> &'static str {
        pick(&TABLE_VIEW_ON_WIKI, lang)
    }

    static TABLE_VIEW_ON_WIKI: [&str; Lang::COUNT] = [
        "在 wiki 中查看",    // zh_cn
        "在 wiki 中檢視",    // zh_tw
        "wiki で見る",       // ja_jp
        "위키에서 보기",     // ko_kr
        "Im Wiki ansehen",   // de_de
        "Voir sur le wiki",  // fr_fr
        "Ver en la wiki",    // es_es
        "Ver na wiki",       // pt_br
        "Посмотреть в вики", // ru_ru
        "Wiki'de görüntüle", // tr_tr
        "Zobacz w wiki",     // pl_pl
        "View on wiki",      // en_us
    ];
}
