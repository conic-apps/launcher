// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The content manager: its four lists, the detail panels and the categories

/// CategoryModsCurseforge strings.
pub mod category_mods_curseforge {
    use super::super::{Lang, active, pick};

    pub fn addons() -> &'static str {
        pick(&TABLE_ADDONS, active())
    }

    pub fn addons_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADDONS, lang)
    }

    static TABLE_ADDONS: [&str; Lang::COUNT] = [
        "附加组件",      // zh_cn
        "附加元件",      // zh_tw
        "アドオン",      // ja_jp
        "애드온",        // ko_kr
        "Erweiterungen", // de_de
        "Extensions",    // fr_fr
        "Complementos",  // es_es
        "Complementos",  // pt_br
        "Дополнения",    // ru_ru
        "Eklentiler",    // tr_tr
        "Dodatki",       // pl_pl
        "Addons",        // en_us
    ];

    pub fn adventure_rpg() -> &'static str {
        pick(&TABLE_ADVENTURE_RPG, active())
    }

    pub fn adventure_rpg_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADVENTURE_RPG, lang)
    }

    static TABLE_ADVENTURE_RPG: [&str; Lang::COUNT] = [
        "冒险与RPG",            // zh_cn
        "冒險與RPG",            // zh_tw
        "アドベンチャー & RPG", // ja_jp
        "모험 & RPG",           // ko_kr
        "Abenteuer & RPG",      // de_de
        "Aventure & RPG",       // fr_fr
        "Aventura y RPG",       // es_es
        "Aventura e RPG",       // pt_br
        "Приключения и RPG",    // ru_ru
        "Macera ve RPG",        // tr_tr
        "Przygoda i RPG",       // pl_pl
        "Adventure & RPG",      // en_us
    ];

    pub fn armor_tools_weapons() -> &'static str {
        pick(&TABLE_ARMOR_TOOLS_WEAPONS, active())
    }

    pub fn armor_tools_weapons_in(lang: Lang) -> &'static str {
        pick(&TABLE_ARMOR_TOOLS_WEAPONS, lang)
    }

    static TABLE_ARMOR_TOOLS_WEAPONS: [&str; Lang::COUNT] = [
        "护甲、工具与武器",                // zh_cn
        "護甲、工具與武器",                // zh_tw
        "防具・ツール・武器",              // ja_jp
        "방어구, 도구 & 무기",             // ko_kr
        "Rüstung, Werkzeuge & Waffen",     // de_de
        "Armures, outils & armes",         // fr_fr
        "Armaduras, herramientas y armas", // es_es
        "Armaduras, ferramentas e armas",  // pt_br
        "Броня, инструменты и оружие",     // ru_ru
        "Zırh, Aletler ve Silahlar",       // tr_tr
        "Zbroje, narzędzia i bronie",      // pl_pl
        "Armor, Tools & Weapons",          // en_us
    ];

    pub fn bug_fixes() -> &'static str {
        pick(&TABLE_BUG_FIXES, active())
    }

    pub fn bug_fixes_in(lang: Lang) -> &'static str {
        pick(&TABLE_BUG_FIXES, lang)
    }

    static TABLE_BUG_FIXES: [&str; Lang::COUNT] = [
        "漏洞修复",              // zh_cn
        "錯誤修復",              // zh_tw
        "バグ修正",              // ja_jp
        "버그 수정",             // ko_kr
        "Fehlerbehebungen",      // de_de
        "Corrections de bugs",   // fr_fr
        "Corrección de errores", // es_es
        "Correção de bugs",      // pt_br
        "Исправление ошибок",    // ru_ru
        "Hata Düzeltmeleri",     // tr_tr
        "Poprawki błędów",       // pl_pl
        "Bug Fixes",             // en_us
    ];

    pub fn cosmetic() -> &'static str {
        pick(&TABLE_COSMETIC, active())
    }

    pub fn cosmetic_in(lang: Lang) -> &'static str {
        pick(&TABLE_COSMETIC, lang)
    }

    static TABLE_COSMETIC: [&str; Lang::COUNT] = [
        "外观装饰",    // zh_cn
        "外觀裝飾",    // zh_tw
        "装飾",        // ja_jp
        "코스메틱",    // ko_kr
        "Kosmetik",    // de_de
        "Cosmétique",  // fr_fr
        "Estético",    // es_es
        "Cosmético",   // pt_br
        "Косметика",   // ru_ru
        "Kozmetik",    // tr_tr
        "Kosmetyczne", // pl_pl
        "Cosmetic",    // en_us
    ];

    pub fn creative_mode() -> &'static str {
        pick(&TABLE_CREATIVE_MODE, active())
    }

    pub fn creative_mode_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATIVE_MODE, lang)
    }

    static TABLE_CREATIVE_MODE: [&str; Lang::COUNT] = [
        "创造模式",             // zh_cn
        "創造模式",             // zh_tw
        "クリエイティブモード", // ja_jp
        "크리에이티브 모드",    // ko_kr
        "Kreativmodus",         // de_de
        "Mode créatif",         // fr_fr
        "Modo creativo",        // es_es
        "Modo criativo",        // pt_br
        "Творческий режим",     // ru_ru
        "Yaratıcı Mod",         // tr_tr
        "Tryb kreatywny",       // pl_pl
        "Creative Mode",        // en_us
    ];

    pub fn education() -> &'static str {
        pick(&TABLE_EDUCATION, active())
    }

    pub fn education_in(lang: Lang) -> &'static str {
        pick(&TABLE_EDUCATION, lang)
    }

    static TABLE_EDUCATION: [&str; Lang::COUNT] = [
        "教育",      // zh_cn
        "教育",      // zh_tw
        "教育",      // ja_jp
        "교육",      // ko_kr
        "Bildung",   // de_de
        "Éducation", // fr_fr
        "Educación", // es_es
        "Educação",  // pt_br
        "Обучение",  // ru_ru
        "Eğitim",    // tr_tr
        "Edukacja",  // pl_pl
        "Education", // en_us
    ];

    pub fn food() -> &'static str {
        pick(&TABLE_FOOD, active())
    }

    pub fn food_in(lang: Lang) -> &'static str {
        pick(&TABLE_FOOD, lang)
    }

    static TABLE_FOOD: [&str; Lang::COUNT] = [
        "食物",       // zh_cn
        "食物",       // zh_tw
        "食料",       // ja_jp
        "음식",       // ko_kr
        "Nahrung",    // de_de
        "Nourriture", // fr_fr
        "Comida",     // es_es
        "Comida",     // pt_br
        "Еда",        // ru_ru
        "Yiyecek",    // tr_tr
        "Jedzenie",   // pl_pl
        "Food",       // en_us
    ];

    pub fn horror() -> &'static str {
        pick(&TABLE_HORROR, active())
    }

    pub fn horror_in(lang: Lang) -> &'static str {
        pick(&TABLE_HORROR, lang)
    }

    static TABLE_HORROR: [&str; Lang::COUNT] = [
        "恐怖",    // zh_cn
        "恐怖",    // zh_tw
        "ホラー",  // ja_jp
        "공포",    // ko_kr
        "Horror",  // de_de
        "Horreur", // fr_fr
        "Terror",  // es_es
        "Terror",  // pt_br
        "Хоррор",  // ru_ru
        "Korku",   // tr_tr
        "Horror",  // pl_pl
        "Horror",  // en_us
    ];

    pub fn library_api() -> &'static str {
        pick(&TABLE_LIBRARY_API, active())
    }

    pub fn library_api_in(lang: Lang) -> &'static str {
        pick(&TABLE_LIBRARY_API, lang)
    }

    static TABLE_LIBRARY_API: [&str; Lang::COUNT] = [
        "库与API",            // zh_cn
        "函式庫與API",        // zh_tw
        "ライブラリ & API",   // ja_jp
        "라이브러리 & API",   // ko_kr
        "Bibliothek & API",   // de_de
        "Bibliothèque & API", // fr_fr
        "Bibliotecas y API",  // es_es
        "Biblioteca e API",   // pt_br
        "Библиотеки и API",   // ru_ru
        "Kütüphane ve API",   // tr_tr
        "Biblioteki i API",   // pl_pl
        "Library & API",      // en_us
    ];

    pub fn magic() -> &'static str {
        pick(&TABLE_MAGIC, active())
    }

    pub fn magic_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAGIC, lang)
    }

    static TABLE_MAGIC: [&str; Lang::COUNT] = [
        "魔法",  // zh_cn
        "魔法",  // zh_tw
        "魔法",  // ja_jp
        "마법",  // ko_kr
        "Magie", // de_de
        "Magie", // fr_fr
        "Magia", // es_es
        "Magia", // pt_br
        "Магия", // ru_ru
        "Büyü",  // tr_tr
        "Magia", // pl_pl
        "Magic", // en_us
    ];

    pub fn maps_info() -> &'static str {
        pick(&TABLE_MAPS_INFO, active())
    }

    pub fn maps_info_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAPS_INFO, lang)
    }

    static TABLE_MAPS_INFO: [&str; Lang::COUNT] = [
        "地图与信息",            // zh_cn
        "地圖與資訊",            // zh_tw
        "地図・情報",            // ja_jp
        "지도 & 정보",           // ko_kr
        "Karten & Infos",        // de_de
        "Cartes & informations", // fr_fr
        "Mapas e información",   // es_es
        "Mapas e informações",   // pt_br
        "Карты и информация",    // ru_ru
        "Haritalar ve Bilgi",    // tr_tr
        "Mapy i informacje",     // pl_pl
        "Maps & Info",           // en_us
    ];

    pub fn miscellaneous() -> &'static str {
        pick(&TABLE_MISCELLANEOUS, active())
    }

    pub fn miscellaneous_in(lang: Lang) -> &'static str {
        pick(&TABLE_MISCELLANEOUS, lang)
    }

    static TABLE_MISCELLANEOUS: [&str; Lang::COUNT] = [
        "杂项",          // zh_cn
        "雜項",          // zh_tw
        "その他",        // ja_jp
        "기타",          // ko_kr
        "Sonstiges",     // de_de
        "Divers",        // fr_fr
        "Varios",        // es_es
        "Diversos",      // pt_br
        "Разное",        // ru_ru
        "Çeşitli",       // tr_tr
        "Różne",         // pl_pl
        "Miscellaneous", // en_us
    ];

    pub fn performance() -> &'static str {
        pick(&TABLE_PERFORMANCE, active())
    }

    pub fn performance_in(lang: Lang) -> &'static str {
        pick(&TABLE_PERFORMANCE, lang)
    }

    static TABLE_PERFORMANCE: [&str; Lang::COUNT] = [
        "性能",               // zh_cn
        "效能",               // zh_tw
        "パフォーマンス",     // ja_jp
        "성능 최적화",        // ko_kr
        "Leistung",           // de_de
        "Performances",       // fr_fr
        "Rendimiento",        // es_es
        "Desempenho",         // pt_br
        "Производительность", // ru_ru
        "Performans",         // tr_tr
        "Wydajność",          // pl_pl
        "Performance",        // en_us
    ];

    pub fn redstone() -> &'static str {
        pick(&TABLE_REDSTONE, active())
    }

    pub fn redstone_in(lang: Lang) -> &'static str {
        pick(&TABLE_REDSTONE, lang)
    }

    static TABLE_REDSTONE: [&str; Lang::COUNT] = [
        "红石",           // zh_cn
        "紅石",           // zh_tw
        "レッドストーン", // ja_jp
        "레드스톤",       // ko_kr
        "Redstone",       // de_de
        "Redstone",       // fr_fr
        "Redstone",       // es_es
        "Redstone",       // pt_br
        "Редстоун",       // ru_ru
        "Redstone",       // tr_tr
        "Redstone",       // pl_pl
        "Redstone",       // en_us
    ];

    pub fn server_utility() -> &'static str {
        pick(&TABLE_SERVER_UTILITY, active())
    }

    pub fn server_utility_in(lang: Lang) -> &'static str {
        pick(&TABLE_SERVER_UTILITY, lang)
    }

    static TABLE_SERVER_UTILITY: [&str; Lang::COUNT] = [
        "服务器实用",               // zh_cn
        "伺服器實用",               // zh_tw
        "サーバーユーティリティ",   // ja_jp
        "서버 유틸리티",            // ko_kr
        "Server-Hilfsfunktionen",   // de_de
        "Utilitaires serveur",      // fr_fr
        "Utilidades de servidor",   // es_es
        "Utilidades para servidor", // pt_br
        "Серверные утилиты",        // ru_ru
        "Sunucu Yardımcıları",      // tr_tr
        "Narzędzia serwerowe",      // pl_pl
        "Server Utility",           // en_us
    ];

    pub fn storage() -> &'static str {
        pick(&TABLE_STORAGE, active())
    }

    pub fn storage_in(lang: Lang) -> &'static str {
        pick(&TABLE_STORAGE, lang)
    }

    static TABLE_STORAGE: [&str; Lang::COUNT] = [
        "存储",           // zh_cn
        "儲存",           // zh_tw
        "ストレージ",     // ja_jp
        "저장",           // ko_kr
        "Lagerung",       // de_de
        "Stockage",       // fr_fr
        "Almacenamiento", // es_es
        "Armazenamento",  // pt_br
        "Хранение",       // ru_ru
        "Depolama",       // tr_tr
        "Przechowywanie", // pl_pl
        "Storage",        // en_us
    ];

    pub fn technology() -> &'static str {
        pick(&TABLE_TECHNOLOGY, active())
    }

    pub fn technology_in(lang: Lang) -> &'static str {
        pick(&TABLE_TECHNOLOGY, lang)
    }

    static TABLE_TECHNOLOGY: [&str; Lang::COUNT] = [
        "科技",         // zh_cn
        "科技",         // zh_tw
        "テクノロジー", // ja_jp
        "기술",         // ko_kr
        "Technologie",  // de_de
        "Technologie",  // fr_fr
        "Tecnología",   // es_es
        "Tecnologia",   // pt_br
        "Технологии",   // ru_ru
        "Teknoloji",    // tr_tr
        "Technologia",  // pl_pl
        "Technology",   // en_us
    ];

    pub fn utility_qol() -> &'static str {
        pick(&TABLE_UTILITY_QOL, active())
    }

    pub fn utility_qol_in(lang: Lang) -> &'static str {
        pick(&TABLE_UTILITY_QOL, lang)
    }

    static TABLE_UTILITY_QOL: [&str; Lang::COUNT] = [
        "实用与QoL",                       // zh_cn
        "實用與QoL",                       // zh_tw
        "ユーティリティ & QoL",            // ja_jp
        "유틸리티 & 편의 기능",            // ko_kr
        "Hilfsfunktionen & Komfort",       // de_de
        "Utilitaires & confort de jeu",    // fr_fr
        "Utilidad y calidad de vida",      // es_es
        "Utilidade e QoL",                 // pt_br
        "Утилиты и QoL",                   // ru_ru
        "Yardımcı Araçlar ve Kolaylıklar", // tr_tr
        "Narzędzia i udogodnienia",        // pl_pl
        "Utility & QoL",                   // en_us
    ];

    pub fn world_generation() -> &'static str {
        pick(&TABLE_WORLD_GENERATION, active())
    }

    pub fn world_generation_in(lang: Lang) -> &'static str {
        pick(&TABLE_WORLD_GENERATION, lang)
    }

    static TABLE_WORLD_GENERATION: [&str; Lang::COUNT] = [
        "世界生成",             // zh_cn
        "世界生成",             // zh_tw
        "ワールド生成",         // ja_jp
        "월드 생성",            // ko_kr
        "Weltgenerierung",      // de_de
        "Génération du monde",  // fr_fr
        "Generación del mundo", // es_es
        "Geração de mundo",     // pt_br
        "Генерация мира",       // ru_ru
        "Dünya Oluşturma",      // tr_tr
        "Generowanie świata",   // pl_pl
        "World Generation",     // en_us
    ];
}

/// CategoryModsModrinth strings.
pub mod category_mods_modrinth {
    use super::super::{Lang, active, pick};

    pub fn adventure() -> &'static str {
        pick(&TABLE_ADVENTURE, active())
    }

    pub fn adventure_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADVENTURE, lang)
    }

    static TABLE_ADVENTURE: [&str; Lang::COUNT] = [
        "冒险",           // zh_cn
        "冒險",           // zh_tw
        "アドベンチャー", // ja_jp
        "모험",           // ko_kr
        "Abenteuer",      // de_de
        "Aventure",       // fr_fr
        "Aventura",       // es_es
        "Aventura",       // pt_br
        "Приключения",    // ru_ru
        "Macera",         // tr_tr
        "Przygoda",       // pl_pl
        "Adventure",      // en_us
    ];

    pub fn cursed() -> &'static str {
        pick(&TABLE_CURSED, active())
    }

    pub fn cursed_in(lang: Lang) -> &'static str {
        pick(&TABLE_CURSED, lang)
    }

    static TABLE_CURSED: [&str; Lang::COUNT] = [
        "诡异",        // zh_cn
        "詭異",        // zh_tw
        "呪い",        // ja_jp
        "저주받은",    // ko_kr
        "Cursed",      // de_de
        "Maudit",      // fr_fr
        "Maldito",     // es_es
        "Amaldiçoado", // pt_br
        "Cursed",      // ru_ru
        "Tuhaf",       // tr_tr
        "Przeklęte",   // pl_pl
        "Cursed",      // en_us
    ];

    pub fn decoration() -> &'static str {
        pick(&TABLE_DECORATION, active())
    }

    pub fn decoration_in(lang: Lang) -> &'static str {
        pick(&TABLE_DECORATION, lang)
    }

    static TABLE_DECORATION: [&str; Lang::COUNT] = [
        "装饰",       // zh_cn
        "裝飾",       // zh_tw
        "装飾",       // ja_jp
        "장식",       // ko_kr
        "Dekoration", // de_de
        "Décoration", // fr_fr
        "Decoración", // es_es
        "Decoração",  // pt_br
        "Декор",      // ru_ru
        "Dekorasyon", // tr_tr
        "Dekoracje",  // pl_pl
        "Decoration", // en_us
    ];

    pub fn economy() -> &'static str {
        pick(&TABLE_ECONOMY, active())
    }

    pub fn economy_in(lang: Lang) -> &'static str {
        pick(&TABLE_ECONOMY, lang)
    }

    static TABLE_ECONOMY: [&str; Lang::COUNT] = [
        "经济",       // zh_cn
        "經濟",       // zh_tw
        "経済",       // ja_jp
        "경제",       // ko_kr
        "Wirtschaft", // de_de
        "Économie",   // fr_fr
        "Economía",   // es_es
        "Economia",   // pt_br
        "Экономика",  // ru_ru
        "Ekonomi",    // tr_tr
        "Ekonomia",   // pl_pl
        "Economy",    // en_us
    ];

    pub fn equipment() -> &'static str {
        pick(&TABLE_EQUIPMENT, active())
    }

    pub fn equipment_in(lang: Lang) -> &'static str {
        pick(&TABLE_EQUIPMENT, lang)
    }

    static TABLE_EQUIPMENT: [&str; Lang::COUNT] = [
        "装备",         // zh_cn
        "裝備",         // zh_tw
        "装備",         // ja_jp
        "장비",         // ko_kr
        "Ausrüstung",   // de_de
        "Équipement",   // fr_fr
        "Equipamiento", // es_es
        "Equipamento",  // pt_br
        "Экипировка",   // ru_ru
        "Ekipman",      // tr_tr
        "Wyposażenie",  // pl_pl
        "Equipment",    // en_us
    ];

    pub fn food() -> &'static str {
        pick(&TABLE_FOOD, active())
    }

    pub fn food_in(lang: Lang) -> &'static str {
        pick(&TABLE_FOOD, lang)
    }

    static TABLE_FOOD: [&str; Lang::COUNT] = [
        "食物",       // zh_cn
        "食物",       // zh_tw
        "食料",       // ja_jp
        "음식",       // ko_kr
        "Nahrung",    // de_de
        "Nourriture", // fr_fr
        "Comida",     // es_es
        "Comida",     // pt_br
        "Еда",        // ru_ru
        "Yiyecek",    // tr_tr
        "Jedzenie",   // pl_pl
        "Food",       // en_us
    ];

    pub fn game_mechanics() -> &'static str {
        pick(&TABLE_GAME_MECHANICS, active())
    }

    pub fn game_mechanics_in(lang: Lang) -> &'static str {
        pick(&TABLE_GAME_MECHANICS, lang)
    }

    static TABLE_GAME_MECHANICS: [&str; Lang::COUNT] = [
        "游戏机制",           // zh_cn
        "遊戲機制",           // zh_tw
        "ゲームメカニクス",   // ja_jp
        "게임 메커니즘",      // ko_kr
        "Spielmechaniken",    // de_de
        "Mécaniques de jeu",  // fr_fr
        "Mecánicas de juego", // es_es
        "Mecânicas de jogo",  // pt_br
        "Игровая механика",   // ru_ru
        "Oyun Mekanikleri",   // tr_tr
        "Mechanika gry",      // pl_pl
        "Game Mechanics",     // en_us
    ];

    pub fn library() -> &'static str {
        pick(&TABLE_LIBRARY, active())
    }

    pub fn library_in(lang: Lang) -> &'static str {
        pick(&TABLE_LIBRARY, lang)
    }

    static TABLE_LIBRARY: [&str; Lang::COUNT] = [
        "库",           // zh_cn
        "函式庫",       // zh_tw
        "ライブラリ",   // ja_jp
        "라이브러리",   // ko_kr
        "Bibliothek",   // de_de
        "Bibliothèque", // fr_fr
        "Biblioteca",   // es_es
        "Biblioteca",   // pt_br
        "Библиотеки",   // ru_ru
        "Kütüphane",    // tr_tr
        "Biblioteka",   // pl_pl
        "Library",      // en_us
    ];

    pub fn magic() -> &'static str {
        pick(&TABLE_MAGIC, active())
    }

    pub fn magic_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAGIC, lang)
    }

    static TABLE_MAGIC: [&str; Lang::COUNT] = [
        "魔法",  // zh_cn
        "魔法",  // zh_tw
        "魔法",  // ja_jp
        "마법",  // ko_kr
        "Magie", // de_de
        "Magie", // fr_fr
        "Magia", // es_es
        "Magia", // pt_br
        "Магия", // ru_ru
        "Büyü",  // tr_tr
        "Magia", // pl_pl
        "Magic", // en_us
    ];

    pub fn management() -> &'static str {
        pick(&TABLE_MANAGEMENT, active())
    }

    pub fn management_in(lang: Lang) -> &'static str {
        pick(&TABLE_MANAGEMENT, lang)
    }

    static TABLE_MANAGEMENT: [&str; Lang::COUNT] = [
        "管理",          // zh_cn
        "管理",          // zh_tw
        "管理",          // ja_jp
        "관리",          // ko_kr
        "Verwaltung",    // de_de
        "Gestion",       // fr_fr
        "Gestión",       // es_es
        "Gerenciamento", // pt_br
        "Управление",    // ru_ru
        "Yönetim",       // tr_tr
        "Zarządzanie",   // pl_pl
        "Management",    // en_us
    ];

    pub fn minigame() -> &'static str {
        pick(&TABLE_MINIGAME, active())
    }

    pub fn minigame_in(lang: Lang) -> &'static str {
        pick(&TABLE_MINIGAME, lang)
    }

    static TABLE_MINIGAME: [&str; Lang::COUNT] = [
        "小游戏",     // zh_cn
        "小遊戲",     // zh_tw
        "ミニゲーム", // ja_jp
        "미니게임",   // ko_kr
        "Minispiel",  // de_de
        "Mini-jeu",   // fr_fr
        "Minijuego",  // es_es
        "Minigame",   // pt_br
        "Мини-игры",  // ru_ru
        "Mini oyun",  // tr_tr
        "Minigra",    // pl_pl
        "Minigame",   // en_us
    ];

    pub fn mobs() -> &'static str {
        pick(&TABLE_MOBS, active())
    }

    pub fn mobs_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOBS, lang)
    }

    static TABLE_MOBS: [&str; Lang::COUNT] = [
        "生物",      // zh_cn
        "生物",      // zh_tw
        "Mob",       // ja_jp
        "몹",        // ko_kr
        "Mobs",      // de_de
        "Mobs",      // fr_fr
        "Criaturas", // es_es
        "Mobs",      // pt_br
        "Мобы",      // ru_ru
        "Moblar",    // tr_tr
        "Moby",      // pl_pl
        "Mobs",      // en_us
    ];

    pub fn optimization() -> &'static str {
        pick(&TABLE_OPTIMIZATION, active())
    }

    pub fn optimization_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPTIMIZATION, lang)
    }

    static TABLE_OPTIMIZATION: [&str; Lang::COUNT] = [
        "优化",          // zh_cn
        "最佳化",        // zh_tw
        "最適化",        // ja_jp
        "최적화",        // ko_kr
        "Optimierung",   // de_de
        "Optimisation",  // fr_fr
        "Optimización",  // es_es
        "Otimização",    // pt_br
        "Оптимизация",   // ru_ru
        "Optimizasyon",  // tr_tr
        "Optymalizacja", // pl_pl
        "Optimization",  // en_us
    ];

    pub fn social() -> &'static str {
        pick(&TABLE_SOCIAL, active())
    }

    pub fn social_in(lang: Lang) -> &'static str {
        pick(&TABLE_SOCIAL, lang)
    }

    static TABLE_SOCIAL: [&str; Lang::COUNT] = [
        "社交",        // zh_cn
        "社交",        // zh_tw
        "ソーシャル",  // ja_jp
        "소셜",        // ko_kr
        "Soziales",    // de_de
        "Social",      // fr_fr
        "Social",      // es_es
        "Social",      // pt_br
        "Социальные",  // ru_ru
        "Sosyal",      // tr_tr
        "Społeczność", // pl_pl
        "Social",      // en_us
    ];

    pub fn storage() -> &'static str {
        pick(&TABLE_STORAGE, active())
    }

    pub fn storage_in(lang: Lang) -> &'static str {
        pick(&TABLE_STORAGE, lang)
    }

    static TABLE_STORAGE: [&str; Lang::COUNT] = [
        "存储",           // zh_cn
        "儲存",           // zh_tw
        "ストレージ",     // ja_jp
        "저장",           // ko_kr
        "Lagerung",       // de_de
        "Stockage",       // fr_fr
        "Almacenamiento", // es_es
        "Armazenamento",  // pt_br
        "Хранение",       // ru_ru
        "Depolama",       // tr_tr
        "Przechowywanie", // pl_pl
        "Storage",        // en_us
    ];

    pub fn technology() -> &'static str {
        pick(&TABLE_TECHNOLOGY, active())
    }

    pub fn technology_in(lang: Lang) -> &'static str {
        pick(&TABLE_TECHNOLOGY, lang)
    }

    static TABLE_TECHNOLOGY: [&str; Lang::COUNT] = [
        "科技",         // zh_cn
        "科技",         // zh_tw
        "テクノロジー", // ja_jp
        "기술",         // ko_kr
        "Technologie",  // de_de
        "Technologie",  // fr_fr
        "Tecnología",   // es_es
        "Tecnologia",   // pt_br
        "Технологии",   // ru_ru
        "Teknoloji",    // tr_tr
        "Technologia",  // pl_pl
        "Technology",   // en_us
    ];

    pub fn transportation() -> &'static str {
        pick(&TABLE_TRANSPORTATION, active())
    }

    pub fn transportation_in(lang: Lang) -> &'static str {
        pick(&TABLE_TRANSPORTATION, lang)
    }

    static TABLE_TRANSPORTATION: [&str; Lang::COUNT] = [
        "交通",           // zh_cn
        "運輸",           // zh_tw
        "輸送",           // ja_jp
        "이동수단",       // ko_kr
        "Transport",      // de_de
        "Transport",      // fr_fr
        "Transporte",     // es_es
        "Transporte",     // pt_br
        "Транспорт",      // ru_ru
        "Ulaşım",         // tr_tr
        "Transport",      // pl_pl
        "Transportation", // en_us
    ];

    pub fn utility() -> &'static str {
        pick(&TABLE_UTILITY, active())
    }

    pub fn utility_in(lang: Lang) -> &'static str {
        pick(&TABLE_UTILITY, lang)
    }

    static TABLE_UTILITY: [&str; Lang::COUNT] = [
        "实用",             // zh_cn
        "實用",             // zh_tw
        "ユーティリティ",   // ja_jp
        "유틸리티",         // ko_kr
        "Hilfsfunktionen",  // de_de
        "Utilitaire",       // fr_fr
        "Utilidad",         // es_es
        "Utilidade",        // pt_br
        "Утилиты",          // ru_ru
        "Yardımcı Araçlar", // tr_tr
        "Narzędzia",        // pl_pl
        "Utility",          // en_us
    ];

    pub fn world_generation() -> &'static str {
        pick(&TABLE_WORLD_GENERATION, active())
    }

    pub fn world_generation_in(lang: Lang) -> &'static str {
        pick(&TABLE_WORLD_GENERATION, lang)
    }

    static TABLE_WORLD_GENERATION: [&str; Lang::COUNT] = [
        "世界生成",             // zh_cn
        "世界生成",             // zh_tw
        "ワールド生成",         // ja_jp
        "월드 생성",            // ko_kr
        "Weltgenerierung",      // de_de
        "Génération du monde",  // fr_fr
        "Generación del mundo", // es_es
        "Geração de mundo",     // pt_br
        "Генерация мира",       // ru_ru
        "Dünya Oluşturma",      // tr_tr
        "Generowanie świata",   // pl_pl
        "World Generation",     // en_us
    ];
}

/// CategoryPacksCurseforge strings.
pub mod category_packs_curseforge {
    use super::super::{Lang, active, pick};

    pub fn adventure_rpg() -> &'static str {
        pick(&TABLE_ADVENTURE_RPG, active())
    }

    pub fn adventure_rpg_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADVENTURE_RPG, lang)
    }

    static TABLE_ADVENTURE_RPG: [&str; Lang::COUNT] = [
        "冒险RPG",              // zh_cn
        "冒險與RPG",            // zh_tw
        "アドベンチャー & RPG", // ja_jp
        "모험 & RPG",           // ko_kr
        "Abenteuer & RPG",      // de_de
        "Aventure & RPG",       // fr_fr
        "Aventura y RPG",       // es_es
        "Aventura e RPG",       // pt_br
        "Приключения и RPG",    // ru_ru
        "Macera ve RPG",        // tr_tr
        "Przygoda i RPG",       // pl_pl
        "Adventure & RPG",      // en_us
    ];

    pub fn combat_pvp() -> &'static str {
        pick(&TABLE_COMBAT_PVP, active())
    }

    pub fn combat_pvp_in(lang: Lang) -> &'static str {
        pick(&TABLE_COMBAT_PVP, lang)
    }

    static TABLE_COMBAT_PVP: [&str; Lang::COUNT] = [
        "战斗PvP",     // zh_cn
        "戰鬥PvP",     // zh_tw
        "戦闘 & PvP",  // ja_jp
        "전투/PvP",    // ko_kr
        "PvP-Kampf",   // de_de
        "Combat PvP",  // fr_fr
        "Combate PvP", // es_es
        "Combate PvP", // pt_br
        "Бой и PvP",   // ru_ru
        "Savaş PvP",   // tr_tr
        "Walka PvP",   // pl_pl
        "Combat PvP",  // en_us
    ];

    pub fn expert() -> &'static str {
        pick(&TABLE_EXPERT, active())
    }

    pub fn expert_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXPERT, lang)
    }

    static TABLE_EXPERT: [&str; Lang::COUNT] = [
        "专家",          // zh_cn
        "專家",          // zh_tw
        "エキスパート",  // ja_jp
        "전문가용",      // ko_kr
        "Experte",       // de_de
        "Expert",        // fr_fr
        "Experto",       // es_es
        "Expert",        // pt_br
        "Экспертные",    // ru_ru
        "Uzman",         // tr_tr
        "Dla ekspertów", // pl_pl
        "Expert",        // en_us
    ];

    pub fn exploration() -> &'static str {
        pick(&TABLE_EXPLORATION, active())
    }

    pub fn exploration_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXPLORATION, lang)
    }

    static TABLE_EXPLORATION: [&str; Lang::COUNT] = [
        "探索",         // zh_cn
        "探索",         // zh_tw
        "探索",         // ja_jp
        "탐험",         // ko_kr
        "Erkundung",    // de_de
        "Exploration",  // fr_fr
        "Exploración",  // es_es
        "Exploração",   // pt_br
        "Исследование", // ru_ru
        "Keşif",        // tr_tr
        "Eksploracja",  // pl_pl
        "Exploration",  // en_us
    ];

    pub fn extra_large() -> &'static str {
        pick(&TABLE_EXTRA_LARGE, active())
    }

    pub fn extra_large_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXTRA_LARGE, lang)
    }

    static TABLE_EXTRA_LARGE: [&str; Lang::COUNT] = [
        "大型整合包",      // zh_cn
        "大型整合包",      // zh_tw
        "超大規模",        // ja_jp
        "초대형",          // ko_kr
        "Extragroß",       // de_de
        "Très volumineux", // fr_fr
        "Extra grandes",   // es_es
        "Extra grande",    // pt_br
        "Очень большие",   // ru_ru
        "Çok Büyük",       // tr_tr
        "Bardzo duże",     // pl_pl
        "Extra Large",     // en_us
    ];

    pub fn ftb_modpacks() -> &'static str {
        pick(&TABLE_FTB_MODPACKS, active())
    }

    pub fn ftb_modpacks_in(lang: Lang) -> &'static str {
        pick(&TABLE_FTB_MODPACKS, lang)
    }

    static TABLE_FTB_MODPACKS: [&str; Lang::COUNT] = [
        "FTB整合包",         // zh_cn
        "FTB整合包",         // zh_tw
        "FTB Modpack",       // ja_jp
        "FTB 모드팩",        // ko_kr
        "FTB-Modpacks",      // de_de
        "Modpacks FTB",      // fr_fr
        "Modpacks de FTB",   // es_es
        "Modpacks FTB",      // pt_br
        "Модпаки FTB",       // ru_ru
        "FTB Mod Paketleri", // tr_tr
        "Modpacki FTB",      // pl_pl
        "FTB Modpacks",      // en_us
    ];

    pub fn hardcore() -> &'static str {
        pick(&TABLE_HARDCORE, active())
    }

    pub fn hardcore_in(lang: Lang) -> &'static str {
        pick(&TABLE_HARDCORE, lang)
    }

    static TABLE_HARDCORE: [&str; Lang::COUNT] = [
        "高难度",     // zh_cn
        "高難度",     // zh_tw
        "ハードコア", // ja_jp
        "하드코어",   // ko_kr
        "Hardcore",   // de_de
        "Hardcore",   // fr_fr
        "Hardcore",   // es_es
        "Hardcore",   // pt_br
        "Хардкор",    // ru_ru
        "Hardcore",   // tr_tr
        "Hardcore",   // pl_pl
        "Hardcore",   // en_us
    ];

    pub fn horror() -> &'static str {
        pick(&TABLE_HORROR, active())
    }

    pub fn horror_in(lang: Lang) -> &'static str {
        pick(&TABLE_HORROR, lang)
    }

    static TABLE_HORROR: [&str; Lang::COUNT] = [
        "恐怖",    // zh_cn
        "恐怖",    // zh_tw
        "ホラー",  // ja_jp
        "호러",    // ko_kr
        "Horror",  // de_de
        "Horreur", // fr_fr
        "Terror",  // es_es
        "Terror",  // pt_br
        "Хоррор",  // ru_ru
        "Korku",   // tr_tr
        "Horror",  // pl_pl
        "Horror",  // en_us
    ];

    pub fn lightweight() -> &'static str {
        pick(&TABLE_LIGHTWEIGHT, active())
    }

    pub fn lightweight_in(lang: Lang) -> &'static str {
        pick(&TABLE_LIGHTWEIGHT, lang)
    }

    static TABLE_LIGHTWEIGHT: [&str; Lang::COUNT] = [
        "轻量整合包",      // zh_cn
        "輕量整合包",      // zh_tw
        "軽量",            // ja_jp
        "경량",            // ko_kr
        "Leichtgewichtig", // de_de
        "Léger",           // fr_fr
        "Ligeros",         // es_es
        "Leve",            // pt_br
        "Легковесные",     // ru_ru
        "Hafif",           // tr_tr
        "Lekkie",          // pl_pl
        "Lightweight",     // en_us
    ];

    pub fn magic() -> &'static str {
        pick(&TABLE_MAGIC, active())
    }

    pub fn magic_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAGIC, lang)
    }

    static TABLE_MAGIC: [&str; Lang::COUNT] = [
        "魔法",  // zh_cn
        "魔法",  // zh_tw
        "魔法",  // ja_jp
        "마법",  // ko_kr
        "Magie", // de_de
        "Magie", // fr_fr
        "Magia", // es_es
        "Magia", // pt_br
        "Магия", // ru_ru
        "Büyü",  // tr_tr
        "Magia", // pl_pl
        "Magic", // en_us
    ];

    pub fn map_based() -> &'static str {
        pick(&TABLE_MAP_BASED, active())
    }

    pub fn map_based_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAP_BASED, lang)
    }

    static TABLE_MAP_BASED: [&str; Lang::COUNT] = [
        "有特定地图",           // zh_cn
        "特定地圖",             // zh_tw
        "マップベース",         // ja_jp
        "맵 기반",              // ko_kr
        "Kartenbasiert",        // de_de
        "Basés sur des cartes", // fr_fr
        "Basados en mapas",     // es_es
        "Baseados em mapa",     // pt_br
        "Карты",                // ru_ru
        "Harita Tabanlı",       // tr_tr
        "Oparte na mapie",      // pl_pl
        "Map-Based",            // en_us
    ];

    pub fn minigame() -> &'static str {
        pick(&TABLE_MINIGAME, active())
    }

    pub fn minigame_in(lang: Lang) -> &'static str {
        pick(&TABLE_MINIGAME, lang)
    }

    static TABLE_MINIGAME: [&str; Lang::COUNT] = [
        "小游戏",     // zh_cn
        "小遊戲",     // zh_tw
        "ミニゲーム", // ja_jp
        "미니게임",   // ko_kr
        "Minispiel",  // de_de
        "Mini-jeu",   // fr_fr
        "Minijuego",  // es_es
        "Minigame",   // pt_br
        "Мини-игры",  // ru_ru
        "Mini oyun",  // tr_tr
        "Minigra",    // pl_pl
        "Minigame",   // en_us
    ];

    pub fn multiplayer() -> &'static str {
        pick(&TABLE_MULTIPLAYER, active())
    }

    pub fn multiplayer_in(lang: Lang) -> &'static str {
        pick(&TABLE_MULTIPLAYER, lang)
    }

    static TABLE_MULTIPLAYER: [&str; Lang::COUNT] = [
        "多人",             // zh_cn
        "多人",             // zh_tw
        "マルチプレイヤー", // ja_jp
        "멀티플레이어",     // ko_kr
        "Mehrspieler",      // de_de
        "Multijoueur",      // fr_fr
        "Multijugador",     // es_es
        "Multijogador",     // pt_br
        "Мультиплеер",      // ru_ru
        "Çok Oyunculu",     // tr_tr
        "Multiplayer",      // pl_pl
        "Multiplayer",      // en_us
    ];

    pub fn quests() -> &'static str {
        pick(&TABLE_QUESTS, active())
    }

    pub fn quests_in(lang: Lang) -> &'static str {
        pick(&TABLE_QUESTS, lang)
    }

    static TABLE_QUESTS: [&str; Lang::COUNT] = [
        "任务",     // zh_cn
        "任務",     // zh_tw
        "クエスト", // ja_jp
        "퀘스트",   // ko_kr
        "Quests",   // de_de
        "Quêtes",   // fr_fr
        "Misiones", // es_es
        "Quests",   // pt_br
        "Квесты",   // ru_ru
        "Görevler", // tr_tr
        "Questy",   // pl_pl
        "Quests",   // en_us
    ];

    pub fn sci_fi() -> &'static str {
        pick(&TABLE_SCI_FI, active())
    }

    pub fn sci_fi_in(lang: Lang) -> &'static str {
        pick(&TABLE_SCI_FI, lang)
    }

    static TABLE_SCI_FI: [&str; Lang::COUNT] = [
        "科幻",               // zh_cn
        "科幻",               // zh_tw
        "SF",                 // ja_jp
        "SF",                 // ko_kr
        "Sci-Fi",             // de_de
        "Science-fiction",    // fr_fr
        "Ciencia ficción",    // es_es
        "Ficção científica",  // pt_br
        "Научная фантастика", // ru_ru
        "Bilim Kurgu",        // tr_tr
        "Sci-Fi",             // pl_pl
        "Sci-Fi",             // en_us
    ];

    pub fn skyblock() -> &'static str {
        pick(&TABLE_SKYBLOCK, active())
    }

    pub fn skyblock_in(lang: Lang) -> &'static str {
        pick(&TABLE_SKYBLOCK, lang)
    }

    static TABLE_SKYBLOCK: [&str; Lang::COUNT] = [
        "空岛",           // zh_cn
        "空島",           // zh_tw
        "スカイブロック", // ja_jp
        "스카이블럭",     // ko_kr
        "Skyblock",       // de_de
        "Skyblock",       // fr_fr
        "Skyblock",       // es_es
        "Skyblock",       // pt_br
        "Skyblock",       // ru_ru
        "Skyblock",       // tr_tr
        "Skyblock",       // pl_pl
        "Skyblock",       // en_us
    ];

    pub fn technology() -> &'static str {
        pick(&TABLE_TECHNOLOGY, active())
    }

    pub fn technology_in(lang: Lang) -> &'static str {
        pick(&TABLE_TECHNOLOGY, lang)
    }

    static TABLE_TECHNOLOGY: [&str; Lang::COUNT] = [
        "科技",         // zh_cn
        "科技",         // zh_tw
        "テクノロジー", // ja_jp
        "기술",         // ko_kr
        "Technologie",  // de_de
        "Technologie",  // fr_fr
        "Tecnología",   // es_es
        "Tecnologia",   // pt_br
        "Технологии",   // ru_ru
        "Teknoloji",    // tr_tr
        "Technologia",  // pl_pl
        "Technology",   // en_us
    ];

    pub fn vanilla_plus() -> &'static str {
        pick(&TABLE_VANILLA_PLUS, active())
    }

    pub fn vanilla_plus_in(lang: Lang) -> &'static str {
        pick(&TABLE_VANILLA_PLUS, lang)
    }

    static TABLE_VANILLA_PLUS: [&str; Lang::COUNT] = [
        "原版增强",     // zh_cn
        "Vanilla Plus", // zh_tw
        "Vanilla+",     // ja_jp
        "Vanilla Plus", // ko_kr
        "Vanilla Plus", // de_de
        "Vanilla Plus", // fr_fr
        "Vanilla Plus", // es_es
        "Vanilla Plus", // pt_br
        "Vanilla Plus", // ru_ru
        "Vanilla Artı", // tr_tr
        "Vanilla Plus", // pl_pl
        "Vanilla Plus", // en_us
    ];
}

/// CategoryPacksModrinth strings.
pub mod category_packs_modrinth {
    use super::super::{Lang, active, pick};

    pub fn adventure() -> &'static str {
        pick(&TABLE_ADVENTURE, active())
    }

    pub fn adventure_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADVENTURE, lang)
    }

    static TABLE_ADVENTURE: [&str; Lang::COUNT] = [
        "冒险",           // zh_cn
        "冒險",           // zh_tw
        "アドベンチャー", // ja_jp
        "모험",           // ko_kr
        "Abenteuer",      // de_de
        "Aventure",       // fr_fr
        "Aventura",       // es_es
        "Aventura",       // pt_br
        "Приключения",    // ru_ru
        "Macera",         // tr_tr
        "Przygoda",       // pl_pl
        "Adventure",      // en_us
    ];

    pub fn challenging() -> &'static str {
        pick(&TABLE_CHALLENGING, active())
    }

    pub fn challenging_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHALLENGING, lang)
    }

    static TABLE_CHALLENGING: [&str; Lang::COUNT] = [
        "挑战",          // zh_cn
        "挑戰",          // zh_tw
        "高難度",        // ja_jp
        "도전적",        // ko_kr
        "Anspruchsvoll", // de_de
        "Difficile",     // fr_fr
        "Desafiante",    // es_es
        "Desafiador",    // pt_br
        "Сложные",       // ru_ru
        "Zorlu",         // tr_tr
        "Wymagające",    // pl_pl
        "Challenging",   // en_us
    ];

    pub fn combat() -> &'static str {
        pick(&TABLE_COMBAT, active())
    }

    pub fn combat_in(lang: Lang) -> &'static str {
        pick(&TABLE_COMBAT, lang)
    }

    static TABLE_COMBAT: [&str; Lang::COUNT] = [
        "战斗",    // zh_cn
        "戰鬥",    // zh_tw
        "戦闘",    // ja_jp
        "전투",    // ko_kr
        "Kampf",   // de_de
        "Combat",  // fr_fr
        "Combate", // es_es
        "Combate", // pt_br
        "Бой",     // ru_ru
        "Savaş",   // tr_tr
        "Walka",   // pl_pl
        "Combat",  // en_us
    ];

    pub fn kitchen_sink() -> &'static str {
        pick(&TABLE_KITCHEN_SINK, active())
    }

    pub fn kitchen_sink_in(lang: Lang) -> &'static str {
        pick(&TABLE_KITCHEN_SINK, lang)
    }

    static TABLE_KITCHEN_SINK: [&str; Lang::COUNT] = [
        "综合",           // zh_cn
        "綜合",           // zh_tw
        "キッチンシンク", // ja_jp
        "키친 싱크",      // ko_kr
        "Kitchen Sink",   // de_de
        "Kitchen Sink",   // fr_fr
        "Kitchen Sink",   // es_es
        "Kitchen Sink",   // pt_br
        "Kitchen Sink",   // ru_ru
        "Kitchen Sink",   // tr_tr
        "Kitchen Sink",   // pl_pl
        "Kitchen Sink",   // en_us
    ];

    pub fn lightweight() -> &'static str {
        pick(&TABLE_LIGHTWEIGHT, active())
    }

    pub fn lightweight_in(lang: Lang) -> &'static str {
        pick(&TABLE_LIGHTWEIGHT, lang)
    }

    static TABLE_LIGHTWEIGHT: [&str; Lang::COUNT] = [
        "轻量",            // zh_cn
        "輕量",            // zh_tw
        "軽量",            // ja_jp
        "경량",            // ko_kr
        "Leichtgewichtig", // de_de
        "Léger",           // fr_fr
        "Ligero",          // es_es
        "Leve",            // pt_br
        "Легковесные",     // ru_ru
        "Hafif",           // tr_tr
        "Lekkie",          // pl_pl
        "Lightweight",     // en_us
    ];

    pub fn magic() -> &'static str {
        pick(&TABLE_MAGIC, active())
    }

    pub fn magic_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAGIC, lang)
    }

    static TABLE_MAGIC: [&str; Lang::COUNT] = [
        "魔法",  // zh_cn
        "魔法",  // zh_tw
        "魔法",  // ja_jp
        "마법",  // ko_kr
        "Magie", // de_de
        "Magie", // fr_fr
        "Magia", // es_es
        "Magia", // pt_br
        "Магия", // ru_ru
        "Büyü",  // tr_tr
        "Magia", // pl_pl
        "Magic", // en_us
    ];

    pub fn multiplayer() -> &'static str {
        pick(&TABLE_MULTIPLAYER, active())
    }

    pub fn multiplayer_in(lang: Lang) -> &'static str {
        pick(&TABLE_MULTIPLAYER, lang)
    }

    static TABLE_MULTIPLAYER: [&str; Lang::COUNT] = [
        "多人",             // zh_cn
        "多人",             // zh_tw
        "マルチプレイヤー", // ja_jp
        "멀티플레이어",     // ko_kr
        "Mehrspieler",      // de_de
        "Multijoueur",      // fr_fr
        "Multijugador",     // es_es
        "Multijogador",     // pt_br
        "Мультиплеер",      // ru_ru
        "Çok Oyunculu",     // tr_tr
        "Multiplayer",      // pl_pl
        "Multiplayer",      // en_us
    ];

    pub fn optimization() -> &'static str {
        pick(&TABLE_OPTIMIZATION, active())
    }

    pub fn optimization_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPTIMIZATION, lang)
    }

    static TABLE_OPTIMIZATION: [&str; Lang::COUNT] = [
        "优化",          // zh_cn
        "最佳化",        // zh_tw
        "最適化",        // ja_jp
        "최적화",        // ko_kr
        "Optimierung",   // de_de
        "Optimisation",  // fr_fr
        "Optimización",  // es_es
        "Otimização",    // pt_br
        "Оптимизация",   // ru_ru
        "Optimizasyon",  // tr_tr
        "Optymalizacja", // pl_pl
        "Optimization",  // en_us
    ];

    pub fn quests() -> &'static str {
        pick(&TABLE_QUESTS, active())
    }

    pub fn quests_in(lang: Lang) -> &'static str {
        pick(&TABLE_QUESTS, lang)
    }

    static TABLE_QUESTS: [&str; Lang::COUNT] = [
        "任务",     // zh_cn
        "任務",     // zh_tw
        "クエスト", // ja_jp
        "퀘스트",   // ko_kr
        "Quests",   // de_de
        "Quêtes",   // fr_fr
        "Misiones", // es_es
        "Quests",   // pt_br
        "Квесты",   // ru_ru
        "Görevler", // tr_tr
        "Questy",   // pl_pl
        "Quests",   // en_us
    ];

    pub fn technology() -> &'static str {
        pick(&TABLE_TECHNOLOGY, active())
    }

    pub fn technology_in(lang: Lang) -> &'static str {
        pick(&TABLE_TECHNOLOGY, lang)
    }

    static TABLE_TECHNOLOGY: [&str; Lang::COUNT] = [
        "科技",         // zh_cn
        "科技",         // zh_tw
        "テクノロジー", // ja_jp
        "기술",         // ko_kr
        "Technologie",  // de_de
        "Technologie",  // fr_fr
        "Tecnología",   // es_es
        "Tecnologia",   // pt_br
        "Технологии",   // ru_ru
        "Teknoloji",    // tr_tr
        "Technologia",  // pl_pl
        "Technology",   // en_us
    ];
}

/// CategoryResourcepacksCurseforge strings.
pub mod category_resourcepacks_curseforge {
    use super::super::{Lang, active, pick};

    pub fn animated() -> &'static str {
        pick(&TABLE_ANIMATED, active())
    }

    pub fn animated_in(lang: Lang) -> &'static str {
        pick(&TABLE_ANIMATED, lang)
    }

    static TABLE_ANIMATED: [&str; Lang::COUNT] = [
        "动态",           // zh_cn
        "動態",           // zh_tw
        "アニメーション", // ja_jp
        "애니메이션",     // ko_kr
        "Animiert",       // de_de
        "Animé",          // fr_fr
        "Animado",        // es_es
        "Animado",        // pt_br
        "Анимированные",  // ru_ru
        "Hareketli",      // tr_tr
        "Animowane",      // pl_pl
        "Animated",       // en_us
    ];

    pub fn data_packs() -> &'static str {
        pick(&TABLE_DATA_PACKS, active())
    }

    pub fn data_packs_in(lang: Lang) -> &'static str {
        pick(&TABLE_DATA_PACKS, lang)
    }

    static TABLE_DATA_PACKS: [&str; Lang::COUNT] = [
        "数据包",            // zh_cn
        "資料包",            // zh_tw
        "データパック",      // ja_jp
        "데이터 팩",         // ko_kr
        "Datenpakete",       // de_de
        "Packs de données",  // fr_fr
        "Paquetes de datos", // es_es
        "Pacotes de dados",  // pt_br
        "Пакеты данных",     // ru_ru
        "Veri Paketleri",    // tr_tr
        "Pakiety danych",    // pl_pl
        "Data Packs",        // en_us
    ];

    pub fn font_packs() -> &'static str {
        pick(&TABLE_FONT_PACKS, active())
    }

    pub fn font_packs_in(lang: Lang) -> &'static str {
        pick(&TABLE_FONT_PACKS, lang)
    }

    static TABLE_FONT_PACKS: [&str; Lang::COUNT] = [
        "字体包",              // zh_cn
        "字型包",              // zh_tw
        "フォントパック",      // ja_jp
        "글꼴 팩",             // ko_kr
        "Schriftpakete",       // de_de
        "Packs de polices",    // fr_fr
        "Paquetes de fuentes", // es_es
        "Pacotes de fontes",   // pt_br
        "Наборы шрифтов",      // ru_ru
        "Yazı Tipi Paketleri", // tr_tr
        "Pakiety czcionek",    // pl_pl
        "Font Packs",          // en_us
    ];

    pub fn medieval() -> &'static str {
        pick(&TABLE_MEDIEVAL, active())
    }

    pub fn medieval_in(lang: Lang) -> &'static str {
        pick(&TABLE_MEDIEVAL, lang)
    }

    static TABLE_MEDIEVAL: [&str; Lang::COUNT] = [
        "中世纪",        // zh_cn
        "中世紀",        // zh_tw
        "中世",          // ja_jp
        "중세",          // ko_kr
        "Mittelalter",   // de_de
        "Médiéval",      // fr_fr
        "Medieval",      // es_es
        "Medieval",      // pt_br
        "Средневековье", // ru_ru
        "Orta Çağ",      // tr_tr
        "Średniowiecze", // pl_pl
        "Medieval",      // en_us
    ];

    pub fn miscellaneous() -> &'static str {
        pick(&TABLE_MISCELLANEOUS, active())
    }

    pub fn miscellaneous_in(lang: Lang) -> &'static str {
        pick(&TABLE_MISCELLANEOUS, lang)
    }

    static TABLE_MISCELLANEOUS: [&str; Lang::COUNT] = [
        "杂项",          // zh_cn
        "雜項",          // zh_tw
        "その他",        // ja_jp
        "기타",          // ko_kr
        "Sonstiges",     // de_de
        "Divers",        // fr_fr
        "Varios",        // es_es
        "Diversos",      // pt_br
        "Разное",        // ru_ru
        "Çeşitli",       // tr_tr
        "Różne",         // pl_pl
        "Miscellaneous", // en_us
    ];

    pub fn mod_support() -> &'static str {
        pick(&TABLE_MOD_ITEMSUPPORT, active())
    }

    pub fn mod_support_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMSUPPORT, lang)
    }

    static TABLE_MOD_ITEMSUPPORT: [&str; Lang::COUNT] = [
        "模组支持",                    // zh_cn
        "模組支援",                    // zh_tw
        "Mod対応",                     // ja_jp
        "모드 지원",                   // ko_kr
        "Mod-Unterstützung",           // de_de
        "Compatibilité avec les mods", // fr_fr
        "Compatibilidad con mods",     // es_es
        "Suporte a mods",              // pt_br
        "Поддержка модов",             // ru_ru
        "Mod Desteği",                 // tr_tr
        "Wsparcie dla modów",          // pl_pl
        "Mod Support",                 // en_us
    ];

    pub fn modern() -> &'static str {
        pick(&TABLE_MODERN, active())
    }

    pub fn modern_in(lang: Lang) -> &'static str {
        pick(&TABLE_MODERN, lang)
    }

    static TABLE_MODERN: [&str; Lang::COUNT] = [
        "现代",        // zh_cn
        "現代",        // zh_tw
        "モダン",      // ja_jp
        "모던한",      // ko_kr
        "Modern",      // de_de
        "Moderne",     // fr_fr
        "Moderno",     // es_es
        "Moderno",     // pt_br
        "Современные", // ru_ru
        "Modern",      // tr_tr
        "Nowoczesne",  // pl_pl
        "Modern",      // en_us
    ];

    pub fn photorealistic() -> &'static str {
        pick(&TABLE_PHOTOREALISTIC, active())
    }

    pub fn photorealistic_in(lang: Lang) -> &'static str {
        pick(&TABLE_PHOTOREALISTIC, lang)
    }

    static TABLE_PHOTOREALISTIC: [&str; Lang::COUNT] = [
        "照片写实",         // zh_cn
        "照片寫實",         // zh_tw
        "フォトリアル",     // ja_jp
        "사실적인",         // ko_kr
        "Fotorealistisch",  // de_de
        "Photoréaliste",    // fr_fr
        "Fotorrealista",    // es_es
        "Fotorrealista",    // pt_br
        "Фотореалистичные", // ru_ru
        "Fotogerçekçi",     // tr_tr
        "Fotorealistyczne", // pl_pl
        "Photorealistic",   // en_us
    ];

    pub fn steampunk() -> &'static str {
        pick(&TABLE_STEAMPUNK, active())
    }

    pub fn steampunk_in(lang: Lang) -> &'static str {
        pick(&TABLE_STEAMPUNK, lang)
    }

    static TABLE_STEAMPUNK: [&str; Lang::COUNT] = [
        "蒸汽朋克",       // zh_cn
        "蒸氣龐克",       // zh_tw
        "スチームパンク", // ja_jp
        "스팀펑크",       // ko_kr
        "Steampunk",      // de_de
        "Steampunk",      // fr_fr
        "Steampunk",      // es_es
        "Steampunk",      // pt_br
        "Стимпанк",       // ru_ru
        "Steampunk",      // tr_tr
        "Steampunk",      // pl_pl
        "Steampunk",      // en_us
    ];

    pub fn traditional() -> &'static str {
        pick(&TABLE_TRADITIONAL, active())
    }

    pub fn traditional_in(lang: Lang) -> &'static str {
        pick(&TABLE_TRADITIONAL, lang)
    }

    static TABLE_TRADITIONAL: [&str; Lang::COUNT] = [
        "传统",             // zh_cn
        "傳統",             // zh_tw
        "トラディショナル", // ja_jp
        "전통적인",         // ko_kr
        "Traditionell",     // de_de
        "Traditionnel",     // fr_fr
        "Tradicional",      // es_es
        "Tradicional",      // pt_br
        "Традиционные",     // ru_ru
        "Geleneksel",       // tr_tr
        "Tradycyjne",       // pl_pl
        "Traditional",      // en_us
    ];
}

/// CategoryResourcepacksModrinth strings.
pub mod category_resourcepacks_modrinth {
    use super::super::{Lang, active, pick};

    pub fn combat() -> &'static str {
        pick(&TABLE_COMBAT, active())
    }

    pub fn combat_in(lang: Lang) -> &'static str {
        pick(&TABLE_COMBAT, lang)
    }

    static TABLE_COMBAT: [&str; Lang::COUNT] = [
        "战斗",    // zh_cn
        "戰鬥",    // zh_tw
        "戦闘",    // ja_jp
        "전투",    // ko_kr
        "Kampf",   // de_de
        "Combat",  // fr_fr
        "Combate", // es_es
        "Combate", // pt_br
        "Бой",     // ru_ru
        "Savaş",   // tr_tr
        "Walka",   // pl_pl
        "Combat",  // en_us
    ];

    pub fn cursed() -> &'static str {
        pick(&TABLE_CURSED, active())
    }

    pub fn cursed_in(lang: Lang) -> &'static str {
        pick(&TABLE_CURSED, lang)
    }

    static TABLE_CURSED: [&str; Lang::COUNT] = [
        "诅咒",        // zh_cn
        "詛咒",        // zh_tw
        "呪い",        // ja_jp
        "저주",        // ko_kr
        "Verflucht",   // de_de
        "Maudit",      // fr_fr
        "Maldito",     // es_es
        "Amaldiçoado", // pt_br
        "Проклятое",   // ru_ru
        "Lanetli",     // tr_tr
        "Przeklęte",   // pl_pl
        "Cursed",      // en_us
    ];

    pub fn decoration() -> &'static str {
        pick(&TABLE_DECORATION, active())
    }

    pub fn decoration_in(lang: Lang) -> &'static str {
        pick(&TABLE_DECORATION, lang)
    }

    static TABLE_DECORATION: [&str; Lang::COUNT] = [
        "装饰",       // zh_cn
        "裝飾",       // zh_tw
        "装飾",       // ja_jp
        "장식",       // ko_kr
        "Dekoration", // de_de
        "Décoration", // fr_fr
        "Decoración", // es_es
        "Decoração",  // pt_br
        "Декор",      // ru_ru
        "Dekorasyon", // tr_tr
        "Dekoracje",  // pl_pl
        "Decoration", // en_us
    ];

    pub fn modded() -> &'static str {
        pick(&TABLE_MODDED, active())
    }

    pub fn modded_in(lang: Lang) -> &'static str {
        pick(&TABLE_MODDED, lang)
    }

    static TABLE_MODDED: [&str; Lang::COUNT] = [
        "模组",          // zh_cn
        "模組",          // zh_tw
        "モッド",        // ja_jp
        "모드",          // ko_kr
        "Modifiziert",   // de_de
        "Moddé",         // fr_fr
        "Modificado",    // es_es
        "Modificado",    // pt_br
        "С модами",      // ru_ru
        "Modlu",         // tr_tr
        "Zmodyfikowane", // pl_pl
        "Modded",        // en_us
    ];

    pub fn realistic() -> &'static str {
        pick(&TABLE_REALISTIC, active())
    }

    pub fn realistic_in(lang: Lang) -> &'static str {
        pick(&TABLE_REALISTIC, lang)
    }

    static TABLE_REALISTIC: [&str; Lang::COUNT] = [
        "写实",         // zh_cn
        "寫實",         // zh_tw
        "リアル",       // ja_jp
        "사실적",       // ko_kr
        "Realistisch",  // de_de
        "Réaliste",     // fr_fr
        "Realista",     // es_es
        "Realista",     // pt_br
        "Реалистичное", // ru_ru
        "Gerçekçi",     // tr_tr
        "Realistyczne", // pl_pl
        "Realistic",    // en_us
    ];

    pub fn simplistic() -> &'static str {
        pick(&TABLE_SIMPLISTIC, active())
    }

    pub fn simplistic_in(lang: Lang) -> &'static str {
        pick(&TABLE_SIMPLISTIC, lang)
    }

    static TABLE_SIMPLISTIC: [&str; Lang::COUNT] = [
        "简约",       // zh_cn
        "簡約",       // zh_tw
        "シンプル",   // ja_jp
        "단순",       // ko_kr
        "Schlicht",   // de_de
        "Simpliste",  // fr_fr
        "Sencillo",   // es_es
        "Simples",    // pt_br
        "Простое",    // ru_ru
        "Sade",       // tr_tr
        "Proste",     // pl_pl
        "Simplistic", // en_us
    ];

    pub fn themed() -> &'static str {
        pick(&TABLE_THEMED, active())
    }

    pub fn themed_in(lang: Lang) -> &'static str {
        pick(&TABLE_THEMED, lang)
    }

    static TABLE_THEMED: [&str; Lang::COUNT] = [
        "主题风格",     // zh_cn
        "主題風格",     // zh_tw
        "テーマ",       // ja_jp
        "테마 기반",    // ko_kr
        "Thematisch",   // de_de
        "Thématique",   // fr_fr
        "Temático",     // es_es
        "Temático",     // pt_br
        "Тематические", // ru_ru
        "Temalı",       // tr_tr
        "Tematyczne",   // pl_pl
        "Themed",       // en_us
    ];

    pub fn tweaks() -> &'static str {
        pick(&TABLE_TWEAKS, active())
    }

    pub fn tweaks_in(lang: Lang) -> &'static str {
        pick(&TABLE_TWEAKS, lang)
    }

    static TABLE_TWEAKS: [&str; Lang::COUNT] = [
        "微调",        // zh_cn
        "微調",        // zh_tw
        "調整",        // ja_jp
        "조정",        // ko_kr
        "Anpassungen", // de_de
        "Ajustements", // fr_fr
        "Ajustes",     // es_es
        "Ajustes",     // pt_br
        "Твики",       // ru_ru
        "Ayarlar",     // tr_tr
        "Poprawki",    // pl_pl
        "Tweaks",      // en_us
    ];

    pub fn utility() -> &'static str {
        pick(&TABLE_UTILITY, active())
    }

    pub fn utility_in(lang: Lang) -> &'static str {
        pick(&TABLE_UTILITY, lang)
    }

    static TABLE_UTILITY: [&str; Lang::COUNT] = [
        "实用",             // zh_cn
        "實用",             // zh_tw
        "ユーティリティ",   // ja_jp
        "유틸리티",         // ko_kr
        "Hilfsfunktionen",  // de_de
        "Utilitaire",       // fr_fr
        "Utilidad",         // es_es
        "Utilidade",        // pt_br
        "Утилиты",          // ru_ru
        "Yardımcı Araçlar", // tr_tr
        "Narzędzia",        // pl_pl
        "Utility",          // en_us
    ];

    pub fn vanilla_like() -> &'static str {
        pick(&TABLE_VANILLA_LIKE, active())
    }

    pub fn vanilla_like_in(lang: Lang) -> &'static str {
        pick(&TABLE_VANILLA_LIKE, lang)
    }

    static TABLE_VANILLA_LIKE: [&str; Lang::COUNT] = [
        "类似原版",           // zh_cn
        "類似原版",           // zh_tw
        "バニラ風",           // ja_jp
        "바닐라풍",           // ko_kr
        "Vanilla-ähnlich",    // de_de
        "Style vanilla",      // fr_fr
        "Estilo vanilla",     // es_es
        "Estilo vanilla",     // pt_br
        "Похоже на ваниль",   // ru_ru
        "Vanilla Benzeri",    // tr_tr
        "Podobne do vanilla", // pl_pl
        "Vanilla Like",       // en_us
    ];
}

/// ContentModsPanel strings.
pub mod content_mods_panel {
    use super::super::{Lang, active, pick};

    pub fn consider_downloading_some_mods_from_the_internet() -> &'static str {
        pick(
            &TABLE_CONSIDER_DOWNLOADING_SOME_MODS_FROM_THE_INTERNET,
            active(),
        )
    }

    pub fn consider_downloading_some_mods_from_the_internet_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_CONSIDER_DOWNLOADING_SOME_MODS_FROM_THE_INTERNET,
            lang,
        )
    }

    static TABLE_CONSIDER_DOWNLOADING_SOME_MODS_FROM_THE_INTERNET: [&str; Lang::COUNT] = [
        "考虑从互联网下载一些模组",                                  // zh_cn
        "考慮從網路下載一些模組",                                    // zh_tw
        "インターネットからModをダウンロードしてみましょう",         // ja_jp
        "인터넷에서 모드를 다운로드해 보세요",                       // ko_kr
        "Lade gegebenenfalls einige Mods aus dem Internet herunter", // de_de
        "Pensez à télécharger des mods depuis Internet",             // fr_fr
        "Considera descargar algunos mods de Internet",              // es_es
        "Considere baixar alguns mods da internet",                  // pt_br
        "Попробуйте скачать моды из интернета",                      // ru_ru
        "İnternetten birkaç mod indirmeyi düşünebilirsiniz",         // tr_tr
        "Rozważ pobranie kilku modów z internetu",                   // pl_pl
        "Consider downloading some mods from the internet",          // en_us
    ];

    pub fn mods() -> &'static str {
        pick(&TABLE_MODS, active())
    }

    pub fn mods_in(lang: Lang) -> &'static str {
        pick(&TABLE_MODS, lang)
    }

    static TABLE_MODS: [&str; Lang::COUNT] = [
        "模组列表", // zh_cn
        "模組列表", // zh_tw
        "Mod",      // ja_jp
        "모드",     // ko_kr
        "Mods",     // de_de
        "Mods",     // fr_fr
        "Mods",     // es_es
        "Mods",     // pt_br
        "Моды",     // ru_ru
        "Modlar",   // tr_tr
        "Mody",     // pl_pl
        "Mods",     // en_us
    ];

    pub fn try_adjusting_keywords_or_filters_and_search_again() -> &'static str {
        pick(
            &TABLE_TRY_ADJUSTING_KEYWORDS_OR_FILTERS_AND_SEARCH_AGAIN,
            active(),
        )
    }

    pub fn try_adjusting_keywords_or_filters_and_search_again_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_TRY_ADJUSTING_KEYWORDS_OR_FILTERS_AND_SEARCH_AGAIN,
            lang,
        )
    }

    static TABLE_TRY_ADJUSTING_KEYWORDS_OR_FILTERS_AND_SEARCH_AGAIN: [&str; Lang::COUNT] = [
        "尝试调整关键词或筛选条件后再次搜索", // zh_cn
        "嘗試調整關鍵字或篩選條件後再次搜尋", // zh_tw
        "キーワードやフィルターを調整して、もう一度検索してください", // ja_jp
        "키워드나 필터를 조정한 후 다시 검색해 보세요", // ko_kr
        "Passe Suchbegriffe oder Filter an und suche erneut", // de_de
        "Essayez d'ajuster les mots-clés ou les filtres, puis relancez la recherche", // fr_fr
        "Prueba a ajustar las palabras clave o los filtros y busca de nuevo", // es_es
        "Tente ajustar as palavras-chave ou os filtros e pesquise novamente", // pt_br
        "Попробуйте изменить ключевые слова или фильтры и выполнить поиск снова", // ru_ru
        "Anahtar kelimeleri veya filtreleri ayarlayıp yeniden aramayı deneyin", // tr_tr
        "Spróbuj zmienić słowa kluczowe lub filtry i wyszukaj ponownie", // pl_pl
        "Try adjusting keywords or filters and search again", // en_us
    ];
}

/// ContentPacksPanel strings.
pub mod content_packs_panel {
    use super::super::{Lang, active, pick};

    pub fn modpacks() -> &'static str {
        pick(&TABLE_MODPACKS, active())
    }

    pub fn modpacks_in(lang: Lang) -> &'static str {
        pick(&TABLE_MODPACKS, lang)
    }

    static TABLE_MODPACKS: [&str; Lang::COUNT] = [
        "整合包列表",    // zh_cn
        "整合包列表",    // zh_tw
        "Modpack",       // ja_jp
        "모드팩",        // ko_kr
        "Modpacks",      // de_de
        "Modpacks",      // fr_fr
        "Modpacks",      // es_es
        "Modpacks",      // pt_br
        "Модпаки",       // ru_ru
        "Mod Paketleri", // tr_tr
        "Modpacki",      // pl_pl
        "Modpacks",      // en_us
    ];

    pub fn try_adjusting_keywords_or_filters_and_search_again() -> &'static str {
        pick(
            &TABLE_TRY_ADJUSTING_KEYWORDS_OR_FILTERS_AND_SEARCH_AGAIN,
            active(),
        )
    }

    pub fn try_adjusting_keywords_or_filters_and_search_again_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_TRY_ADJUSTING_KEYWORDS_OR_FILTERS_AND_SEARCH_AGAIN,
            lang,
        )
    }

    static TABLE_TRY_ADJUSTING_KEYWORDS_OR_FILTERS_AND_SEARCH_AGAIN: [&str; Lang::COUNT] = [
        "尝试调整关键词或筛选条件后再次搜索", // zh_cn
        "嘗試調整關鍵字或篩選條件後再次搜尋", // zh_tw
        "キーワードやフィルターを調整して、もう一度検索してください", // ja_jp
        "키워드나 필터를 조정한 후 다시 검색해 보세요", // ko_kr
        "Passe Suchbegriffe oder Filter an und suche erneut", // de_de
        "Essayez d'ajuster les mots-clés ou les filtres, puis relancez la recherche", // fr_fr
        "Prueba a ajustar las palabras clave o los filtros y busca de nuevo", // es_es
        "Tente ajustar as palavras-chave ou os filtros e pesquise novamente", // pt_br
        "Попробуйте изменить ключевые слова или фильтры и выполнить поиск снова", // ru_ru
        "Anahtar kelimeleri veya filtreleri ayarlayıp yeniden aramayı deneyin", // tr_tr
        "Spróbuj zmienić słowa kluczowe lub filtry i wyszukaj ponownie", // pl_pl
        "Try adjusting keywords or filters and search again", // en_us
    ];
}

/// ContentResourcepacksPanel strings.
pub mod content_resourcepacks_panel {
    use super::super::{Lang, active, pick};

    pub fn consider_downloading_some_resource_packs_from_the_internet() -> &'static str {
        pick(
            &TABLE_CONSIDER_DOWNLOADING_SOME_RESOURCE_PACKS_FROM_THE_INTERNET,
            active(),
        )
    }

    pub fn consider_downloading_some_resource_packs_from_the_internet_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_CONSIDER_DOWNLOADING_SOME_RESOURCE_PACKS_FROM_THE_INTERNET,
            lang,
        )
    }

    static TABLE_CONSIDER_DOWNLOADING_SOME_RESOURCE_PACKS_FROM_THE_INTERNET: [&str; Lang::COUNT] = [
        "考虑从互联网下载一些资源包",                                   // zh_cn
        "考慮從網路下載一些資源包",                                     // zh_tw
        "インターネットからリソースパックをダウンロードしてみましょう", // ja_jp
        "인터넷에서 리소스 팩을 다운로드해 보세요",                     // ko_kr
        "Lade gegebenenfalls einige Ressourcenpakete aus dem Internet herunter", // de_de
        "Pensez à télécharger des packs de ressources depuis Internet", // fr_fr
        "Considera descargar algunos paquetes de recursos de Internet", // es_es
        "Considere baixar alguns pacotes de recursos da internet",      // pt_br
        "Попробуйте скачать ресурспаки из интернета",                   // ru_ru
        "İnternetten birkaç kaynak paketi indirmeyi düşünebilirsiniz",  // tr_tr
        "Rozważ pobranie kilku paczek zasobów z internetu",             // pl_pl
        "Consider downloading some resource packs from the internet",   // en_us
    ];

    pub fn resource_packs() -> &'static str {
        pick(&TABLE_RESOURCE_PACKS, active())
    }

    pub fn resource_packs_in(lang: Lang) -> &'static str {
        pick(&TABLE_RESOURCE_PACKS, lang)
    }

    static TABLE_RESOURCE_PACKS: [&str; Lang::COUNT] = [
        "资源包列表",           // zh_cn
        "資源包列表",           // zh_tw
        "リソースパック",       // ja_jp
        "리소스 팩",            // ko_kr
        "Ressourcenpakete",     // de_de
        "Packs de ressources",  // fr_fr
        "Paquetes de recursos", // es_es
        "Pacotes de recursos",  // pt_br
        "Ресурспаки",           // ru_ru
        "Kaynak Paketleri",     // tr_tr
        "Paczki zasobów",       // pl_pl
        "Resource Packs",       // en_us
    ];

    pub fn try_adjusting_keywords_or_filters_and_search_again() -> &'static str {
        pick(
            &TABLE_TRY_ADJUSTING_KEYWORDS_OR_FILTERS_AND_SEARCH_AGAIN,
            active(),
        )
    }

    pub fn try_adjusting_keywords_or_filters_and_search_again_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_TRY_ADJUSTING_KEYWORDS_OR_FILTERS_AND_SEARCH_AGAIN,
            lang,
        )
    }

    static TABLE_TRY_ADJUSTING_KEYWORDS_OR_FILTERS_AND_SEARCH_AGAIN: [&str; Lang::COUNT] = [
        "尝试调整关键词或筛选条件后再次搜索", // zh_cn
        "嘗試調整關鍵字或篩選條件後再次搜尋", // zh_tw
        "キーワードやフィルターを調整して、もう一度検索してください", // ja_jp
        "키워드나 필터를 조정한 후 다시 검색해 보세요", // ko_kr
        "Passe Suchbegriffe oder Filter an und suche erneut", // de_de
        "Essayez d'ajuster les mots-clés ou les filtres, puis relancez la recherche", // fr_fr
        "Prueba a ajustar las palabras clave o los filtros y busca de nuevo", // es_es
        "Tente ajustar as palavras-chave ou os filtros e pesquise novamente", // pt_br
        "Попробуйте изменить ключевые слова или фильтры и выполнить поиск снова", // ru_ru
        "Anahtar kelimeleri veya filtreleri ayarlayıp yeniden aramayı deneyin", // tr_tr
        "Spróbuj zmienić słowa kluczowe lub filtry i wyszukaj ponownie", // pl_pl
        "Try adjusting keywords or filters and search again", // en_us
    ];
}

/// ContentSavesPanel strings.
pub mod content_saves_panel {
    use super::super::{Lang, active, pick};

    pub fn consider_launching_the_game_and_creating_some_saves() -> &'static str {
        pick(
            &TABLE_CONSIDER_LAUNCHING_THE_GAME_AND_CREATING_SOME_SAVES,
            active(),
        )
    }

    pub fn consider_launching_the_game_and_creating_some_saves_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_CONSIDER_LAUNCHING_THE_GAME_AND_CREATING_SOME_SAVES,
            lang,
        )
    }

    static TABLE_CONSIDER_LAUNCHING_THE_GAME_AND_CREATING_SOME_SAVES: [&str; Lang::COUNT] = [
        "考虑启动游戏并创建一些存档",                                 // zh_cn
        "考慮啟動遊戲並建立一些存檔",                                 // zh_tw
        "ゲームを起動してワールドを作成してみましょう",               // ja_jp
        "게임을 실행하여 월드를 만들어 보세요",                       // ko_kr
        "Starte gegebenenfalls das Spiel und erstelle einige Welten", // de_de
        "Lancez le jeu et créez quelques sauvegardes",                // fr_fr
        "Considera iniciar el juego y crear algunas partidas",        // es_es
        "Considere abrir o jogo e criar alguns mundos",               // pt_br
        "Попробуйте запустить игру и создать сохранения",             // ru_ru
        "Oyunu başlatıp birkaç kayıt oluşturmayı düşünebilirsiniz",   // tr_tr
        "Rozważ uruchomienie gry i stworzenie kilku światów",         // pl_pl
        "Consider launching the game and creating some saves",        // en_us
    ];

    pub fn saves() -> &'static str {
        pick(&TABLE_SAVES, active())
    }

    pub fn saves_in(lang: Lang) -> &'static str {
        pick(&TABLE_SAVES, lang)
    }

    static TABLE_SAVES: [&str; Lang::COUNT] = [
        "存档列表",           // zh_cn
        "存檔列表",           // zh_tw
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

/// ContentText strings.
pub mod content_text {
    use super::super::{Lang, active, pick};

    pub fn adventure() -> &'static str {
        pick(&TABLE_ADVENTURE, active())
    }

    pub fn adventure_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADVENTURE, lang)
    }

    static TABLE_ADVENTURE: [&str; Lang::COUNT] = [
        "冒险",           // zh_cn
        "冒險",           // zh_tw
        "アドベンチャー", // ja_jp
        "어드벤처",       // ko_kr
        "Abenteuer",      // de_de
        "Aventure",       // fr_fr
        "Aventura",       // es_es
        "Aventura",       // pt_br
        "Приключение",    // ru_ru
        "Macera",         // tr_tr
        "Przygodowy",     // pl_pl
        "Adventure",      // en_us
    ];

    pub fn category() -> &'static str {
        pick(&TABLE_CATEGORY, active())
    }

    pub fn category_in(lang: Lang) -> &'static str {
        pick(&TABLE_CATEGORY, lang)
    }

    static TABLE_CATEGORY: [&str; Lang::COUNT] = [
        "分类",      // zh_cn
        "分類",      // zh_tw
        "カテゴリ",  // ja_jp
        "카테고리",  // ko_kr
        "Kategorie", // de_de
        "Catégorie", // fr_fr
        "Categoría", // es_es
        "Categoria", // pt_br
        "Категория", // ru_ru
        "Kategori",  // tr_tr
        "Kategoria", // pl_pl
        "Category",  // en_us
    ];

    pub fn cheats() -> &'static str {
        pick(&TABLE_CHEATS, active())
    }

    pub fn cheats_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHEATS, lang)
    }

    static TABLE_CHEATS: [&str; Lang::COUNT] = [
        "作弊",     // zh_cn
        "作弊",     // zh_tw
        "チート",   // ja_jp
        "치트",     // ko_kr
        "Cheats",   // de_de
        "Triche",   // fr_fr
        "Trucos",   // es_es
        "Truques",  // pt_br
        "Читы",     // ru_ru
        "Hileler",  // tr_tr
        "Oszustwa", // pl_pl
        "Cheats",   // en_us
    ];

    pub fn creative() -> &'static str {
        pick(&TABLE_CREATIVE, active())
    }

    pub fn creative_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATIVE, lang)
    }

    static TABLE_CREATIVE: [&str; Lang::COUNT] = [
        "创造",           // zh_cn
        "創造",           // zh_tw
        "クリエイティブ", // ja_jp
        "크리에이티브",   // ko_kr
        "Kreativ",        // de_de
        "Créatif",        // fr_fr
        "Creativo",       // es_es
        "Criativo",       // pt_br
        "Творческий",     // ru_ru
        "Yaratıcı",       // tr_tr
        "Kreatywny",      // pl_pl
        "Creative",       // en_us
    ];

    pub fn favorites() -> &'static str {
        pick(&TABLE_FAVORITES, active())
    }

    pub fn favorites_in(lang: Lang) -> &'static str {
        pick(&TABLE_FAVORITES, lang)
    }

    static TABLE_FAVORITES: [&str; Lang::COUNT] = [
        "收藏",       // zh_cn
        "收藏",       // zh_tw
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

    pub fn last_played() -> &'static str {
        pick(&TABLE_LAST_PLAYED, active())
    }

    pub fn last_played_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAST_PLAYED, lang)
    }

    static TABLE_LAST_PLAYED: [&str; Lang::COUNT] = [
        "上次游玩: ",         // zh_cn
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

    pub fn loader() -> &'static str {
        pick(&TABLE_LOADER, active())
    }

    pub fn loader_in(lang: Lang) -> &'static str {
        pick(&TABLE_LOADER, lang)
    }

    static TABLE_LOADER: [&str; Lang::COUNT] = [
        "加载器",    // zh_cn
        "載入器",    // zh_tw
        "ローダー",  // ja_jp
        "로더",      // ko_kr
        "Loader",    // de_de
        "Loader",    // fr_fr
        "Cargador",  // es_es
        "Loader",    // pt_br
        "Загрузчик", // ru_ru
        "Yükleyici", // tr_tr
        "Loader",    // pl_pl
        "Loader",    // en_us
    ];

    pub fn mod_info() -> &'static str {
        pick(&TABLE_MOD_ITEMINFO, active())
    }

    pub fn mod_info_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMINFO, lang)
    }

    static TABLE_MOD_ITEMINFO: [&str; Lang::COUNT] = [
        "模组信息",                // zh_cn
        "模組資訊",                // zh_tw
        "Mod情報",                 // ja_jp
        "모드 정보",               // ko_kr
        "Mod-Informationen",       // de_de
        "Informations sur le mod", // fr_fr
        "Información del mod",     // es_es
        "Informações do mod",      // pt_br
        "О моде",                  // ru_ru
        "Mod bilgisi",             // tr_tr
        "Informacje o modzie",     // pl_pl
        "Mod info",                // en_us
    ];

    pub fn modpack_info() -> &'static str {
        pick(&TABLE_MODPACK_INFO, active())
    }

    pub fn modpack_info_in(lang: Lang) -> &'static str {
        pick(&TABLE_MODPACK_INFO, lang)
    }

    static TABLE_MODPACK_INFO: [&str; Lang::COUNT] = [
        "整合包信息",                  // zh_cn
        "整合包資訊",                  // zh_tw
        "Modpack情報",                 // ja_jp
        "모드팩 정보",                 // ko_kr
        "Modpack-Informationen",       // de_de
        "Informations sur le modpack", // fr_fr
        "Información del modpack",     // es_es
        "Informações do modpack",      // pt_br
        "О модпаке",                   // ru_ru
        "Mod paketi bilgisi",          // tr_tr
        "Informacje o modpacku",       // pl_pl
        "Modpack info",                // en_us
    ];

    pub fn resource_pack_info() -> &'static str {
        pick(&TABLE_RESOURCE_PACK_INFO, active())
    }

    pub fn resource_pack_info_in(lang: Lang) -> &'static str {
        pick(&TABLE_RESOURCE_PACK_INFO, lang)
    }

    static TABLE_RESOURCE_PACK_INFO: [&str; Lang::COUNT] = [
        "资源包信息",                             // zh_cn
        "資源包資訊",                             // zh_tw
        "リソースパック情報",                     // ja_jp
        "리소스 팩 정보",                         // ko_kr
        "Ressourcenpaket-Informationen",          // de_de
        "Informations sur le pack de ressources", // fr_fr
        "Información del paquete de recursos",    // es_es
        "Informações do pacote de recursos",      // pt_br
        "О ресурспаке",                           // ru_ru
        "Kaynak paketi bilgisi",                  // tr_tr
        "Informacje o paczce zasobów",            // pl_pl
        "Resource pack info",                     // en_us
    ];

    pub fn search_modpacks() -> &'static str {
        pick(&TABLE_SEARCH_MODPACKS, active())
    }

    pub fn search_modpacks_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_MODPACKS, lang)
    }

    static TABLE_SEARCH_MODPACKS: [&str; Lang::COUNT] = [
        "搜索整合包...",              // zh_cn
        "搜尋整合包...",              // zh_tw
        "Modpackを検索...",           // ja_jp
        "모드팩 검색...",             // ko_kr
        "Modpacks suchen...",         // de_de
        "Rechercher des modpacks...", // fr_fr
        "Buscar modpacks...",         // es_es
        "Pesquisar modpacks...",      // pt_br
        "Поиск модпаков...",          // ru_ru
        "Mod paketi ara...",          // tr_tr
        "Szukaj modpacków...",        // pl_pl
        "Search modpacks...",         // en_us
    ];

    pub fn search_mods() -> &'static str {
        pick(&TABLE_SEARCH_MODS, active())
    }

    pub fn search_mods_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_MODS, lang)
    }

    static TABLE_SEARCH_MODS: [&str; Lang::COUNT] = [
        "搜索模组...",            // zh_cn
        "搜尋模組...",            // zh_tw
        "Modを検索...",           // ja_jp
        "모드 검색...",           // ko_kr
        "Mods suchen...",         // de_de
        "Rechercher des mods...", // fr_fr
        "Buscar mods...",         // es_es
        "Pesquisar mods...",      // pt_br
        "Поиск модов...",         // ru_ru
        "Mod ara...",             // tr_tr
        "Szukaj modów...",        // pl_pl
        "Search mods...",         // en_us
    ];

    pub fn search_resource_packs() -> &'static str {
        pick(&TABLE_SEARCH_RESOURCE_PACKS, active())
    }

    pub fn search_resource_packs_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_RESOURCE_PACKS, lang)
    }

    static TABLE_SEARCH_RESOURCE_PACKS: [&str; Lang::COUNT] = [
        "搜索资源包...",                         // zh_cn
        "搜尋資源包...",                         // zh_tw
        "リソースパックを検索...",               // ja_jp
        "리소스 팩 검색...",                     // ko_kr
        "Ressourcenpakete suchen...",            // de_de
        "Rechercher des packs de ressources...", // fr_fr
        "Buscar paquetes de recursos...",        // es_es
        "Pesquisar pacotes de recursos...",      // pt_br
        "Поиск ресурспаков...",                  // ru_ru
        "Kaynak paketi ara...",                  // tr_tr
        "Szukaj paczek zasobów...",              // pl_pl
        "Search resource packs...",              // en_us
    ];

    pub fn spectator() -> &'static str {
        pick(&TABLE_SPECTATOR, active())
    }

    pub fn spectator_in(lang: Lang) -> &'static str {
        pick(&TABLE_SPECTATOR, lang)
    }

    static TABLE_SPECTATOR: [&str; Lang::COUNT] = [
        "旁观",           // zh_cn
        "旁觀",           // zh_tw
        "スペクテイター", // ja_jp
        "관전자",         // ko_kr
        "Zuschauer",      // de_de
        "Spectateur",     // fr_fr
        "Espectador",     // es_es
        "Espectador",     // pt_br
        "Наблюдатель",    // ru_ru
        "İzleyici",       // tr_tr
        "Obserwator",     // pl_pl
        "Spectator",      // en_us
    ];

    pub fn survival() -> &'static str {
        pick(&TABLE_SURVIVAL, active())
    }

    pub fn survival_in(lang: Lang) -> &'static str {
        pick(&TABLE_SURVIVAL, lang)
    }

    static TABLE_SURVIVAL: [&str; Lang::COUNT] = [
        "生存",          // zh_cn
        "生存",          // zh_tw
        "サバイバル",    // ja_jp
        "서바이벌",      // ko_kr
        "Überleben",     // de_de
        "Survie",        // fr_fr
        "Supervivencia", // es_es
        "Sobrevivência", // pt_br
        "Выживание",     // ru_ru
        "Hayatta Kalma", // tr_tr
        "Przetrwanie",   // pl_pl
        "Survival",      // en_us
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

    pub fn disabled() -> &'static str {
        pick(&TABLE_DISABLED, active())
    }

    pub fn disabled_in(lang: Lang) -> &'static str {
        pick(&TABLE_DISABLED, lang)
    }

    static TABLE_DISABLED: [&str; Lang::COUNT] = [
        "[已禁用] ",      // zh_cn
        "[已停用] ",      // zh_tw
        "[無効] ",        // ja_jp
        "[비활성화됨] ",  // ko_kr
        "[Deaktiviert] ", // de_de
        "[Désactivé] ",   // fr_fr
        "[Desactivado] ", // es_es
        "[Desativado] ",  // pt_br
        "[Отключен] ",    // ru_ru
        "[Devre dışı] ",  // tr_tr
        "[Wyłączony] ",   // pl_pl
        "[Disabled] ",    // en_us
    ];
}

/// PanelFailure strings.
pub mod panel_failure {
    use super::super::{Lang, active, pick};

    pub fn check_your_connection_then_click_here_to_retry() -> &'static str {
        pick(
            &TABLE_CHECK_YOUR_CONNECTION_THEN_CLICK_HERE_TO_RETRY,
            active(),
        )
    }

    pub fn check_your_connection_then_click_here_to_retry_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHECK_YOUR_CONNECTION_THEN_CLICK_HERE_TO_RETRY, lang)
    }

    static TABLE_CHECK_YOUR_CONNECTION_THEN_CLICK_HERE_TO_RETRY: [&str; Lang::COUNT] = [
        "请检查网络连接，然后点击此处重试", // zh_cn
        "請檢查網路連線，然後點擊此處重試", // zh_tw
        "接続を確認してから、ここをクリックして再試行してください", // ja_jp
        "연결을 확인한 후 여기를 클릭해 다시 시도하세요", // ko_kr
        "Prüfe deine Verbindung und klicke dann hier, um es erneut zu versuchen", // de_de
        "Vérifiez votre connexion, puis cliquez ici pour réessayer", // fr_fr
        "Comprueba tu conexión y haz clic aquí para reintentar", // es_es
        "Verifique sua conexão e clique aqui para tentar novamente", // pt_br
        "Проверьте подключение и нажмите здесь, чтобы повторить", // ru_ru
        "Bağlantını kontrol edip yeniden denemek için buraya tıkla", // tr_tr
        "Sprawdź połączenie, a następnie kliknij tutaj, aby spróbować ponownie", // pl_pl
        "Check your connection, then click here to retry", // en_us
    ];

    pub fn connection_failed() -> &'static str {
        pick(&TABLE_CONNECTION_FAILED, active())
    }

    pub fn connection_failed_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONNECTION_FAILED, lang)
    }

    static TABLE_CONNECTION_FAILED: [&str; Lang::COUNT] = [
        "连接失败",                    // zh_cn
        "連線失敗",                    // zh_tw
        "接続に失敗しました",          // ja_jp
        "연결 실패",                   // ko_kr
        "Verbindung fehlgeschlagen",   // de_de
        "Échec de la connexion",       // fr_fr
        "Error de conexión",           // es_es
        "Falha na conexão",            // pt_br
        "Не удалось подключиться",     // ru_ru
        "Bağlantı başarısız",          // tr_tr
        "Połączenie nie powiodło się", // pl_pl
        "Connection failed",           // en_us
    ];
}

/// SaveDetailsPanel strings.
pub mod save_details_panel {
    use super::super::{Lang, active, pick};

    pub fn last_played_at() -> &'static str {
        pick(&TABLE_LAST_PLAYED_AT, active())
    }

    pub fn last_played_at_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAST_PLAYED_AT, lang)
    }

    static TABLE_LAST_PLAYED_AT: [&str; Lang::COUNT] = [
        "最后游玩于",          // zh_cn
        "最後遊玩於",          // zh_tw
        "最終プレイ日時",      // ja_jp
        "마지막 플레이 일시",  // ko_kr
        "Zuletzt gespielt am", // de_de
        "Dernière partie le",  // fr_fr
        "Última partida el",   // es_es
        "Última partida em",   // pt_br
        "Последний запуск",    // ru_ru
        "Son oynanma tarihi",  // tr_tr
        "Ostatnio grano",      // pl_pl
        "Last played at",      // en_us
    ];

    pub fn map_preview_not_supported() -> &'static str {
        pick(&TABLE_MAP_PREVIEW_NOT_SUPPORTED, active())
    }

    pub fn map_preview_not_supported_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAP_PREVIEW_NOT_SUPPORTED, lang)
    }

    static TABLE_MAP_PREVIEW_NOT_SUPPORTED: [&str; Lang::COUNT] = [
        "地图预览暂不支持",                        // zh_cn
        "地圖預覽暫不支援",                        // zh_tw
        "マッププレビューは未対応です",            // ja_jp
        "지도 미리보기를 지원하지 않습니다",       // ko_kr
        "Kartenvorschau nicht unterstützt",        // de_de
        "Aperçu de la carte non pris en charge",   // fr_fr
        "Vista previa del mapa no compatible",     // es_es
        "Pré-visualização do mapa não compatível", // pt_br
        "Предпросмотр карты не поддерживается",    // ru_ru
        "Harita önizlemesi desteklenmiyor",        // tr_tr
        "Podgląd mapy nieobsługiwany",             // pl_pl
        "Map preview not supported",               // en_us
    ];

    pub fn save_info() -> &'static str {
        pick(&TABLE_SAVE_INFO, active())
    }

    pub fn save_info_in(lang: Lang) -> &'static str {
        pick(&TABLE_SAVE_INFO, lang)
    }

    static TABLE_SAVE_INFO: [&str; Lang::COUNT] = [
        "存档信息",                       // zh_cn
        "存檔資訊",                       // zh_tw
        "ワールド情報",                   // ja_jp
        "월드 정보",                      // ko_kr
        "Welt-Informationen",             // de_de
        "Informations sur la sauvegarde", // fr_fr
        "Información de la partida",      // es_es
        "Informações do mundo",           // pt_br
        "О сохранении",                   // ru_ru
        "Kayıt bilgisi",                  // tr_tr
        "Informacje o świecie",           // pl_pl
        "Save info",                      // en_us
    ];

    pub fn this_world_s_format_is_not_supported_by_the_map_preview() -> &'static str {
        pick(
            &TABLE_THIS_WORLD_S_FORMAT_IS_NOT_SUPPORTED_BY_THE_MAP_PREVIEW,
            active(),
        )
    }

    pub fn this_world_s_format_is_not_supported_by_the_map_preview_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_THIS_WORLD_S_FORMAT_IS_NOT_SUPPORTED_BY_THE_MAP_PREVIEW,
            lang,
        )
    }

    static TABLE_THIS_WORLD_S_FORMAT_IS_NOT_SUPPORTED_BY_THE_MAP_PREVIEW: [&str; Lang::COUNT] = [
        "地图预览不支持该世界使用的存档格式。", // zh_cn
        "地圖預覽不支援此世界使用的存檔格式。", // zh_tw
        "このワールドの形式はマッププレビューでサポートされていません。", // ja_jp
        "이 월드의 형식은 지도 미리보기에서 지원하지 않습니다.", // ko_kr
        "Das Format dieser Welt wird von der Kartenvorschau nicht unterstützt.", // de_de
        "Le format de ce monde n'est pas pris en charge par l'aperçu de la carte.", // fr_fr
        "La vista previa del mapa no admite el formato de este mundo.", // es_es
        "O formato deste mundo não é compatível com a pré-visualização do mapa.", // pt_br
        "Формат этого мира не поддерживается предпросмотром карты.", // ru_ru
        "Bu dünyanın biçimi harita önizlemesi tarafından desteklenmiyor.", // tr_tr
        "Format tego świata nie jest obsługiwany przez podgląd mapy.", // pl_pl
        "This world's format is not supported by the map preview.", // en_us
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
/// DetailsPanel strings.
pub mod details_panel {
    use super::super::{Lang, active, pick};

    pub fn mod_info() -> &'static str {
        pick(&TABLE_MOD_ITEMINFO, active())
    }

    pub fn mod_info_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMINFO, lang)
    }

    static TABLE_MOD_ITEMINFO: [&str; Lang::COUNT] = [
        "模组信息",                // zh_cn
        "模組資訊",                // zh_tw
        "Mod情報",                 // ja_jp
        "모드 정보",               // ko_kr
        "Mod-Informationen",       // de_de
        "Informations sur le mod", // fr_fr
        "Información del mod",     // es_es
        "Informações do mod",      // pt_br
        "О моде",                  // ru_ru
        "Mod bilgisi",             // tr_tr
        "Informacje o modzie",     // pl_pl
        "Mod info",                // en_us
    ];

    pub fn resource_pack_info() -> &'static str {
        pick(&TABLE_RESOURCE_PACK_INFO, active())
    }

    pub fn resource_pack_info_in(lang: Lang) -> &'static str {
        pick(&TABLE_RESOURCE_PACK_INFO, lang)
    }

    static TABLE_RESOURCE_PACK_INFO: [&str; Lang::COUNT] = [
        "资源包信息",                             // zh_cn
        "資源包資訊",                             // zh_tw
        "リソースパック情報",                     // ja_jp
        "리소스 팩 정보",                         // ko_kr
        "Ressourcenpaket-Informationen",          // de_de
        "Informations sur le pack de ressources", // fr_fr
        "Información del paquete de recursos",    // es_es
        "Informações do pacote de recursos",      // pt_br
        "О ресурспаке",                           // ru_ru
        "Kaynak paketi bilgisi",                  // tr_tr
        "Informacje o paczce zasobów",            // pl_pl
        "Resource pack info",                     // en_us
    ];

    pub fn modpack_info() -> &'static str {
        pick(&TABLE_MODPACK_INFO, active())
    }

    pub fn modpack_info_in(lang: Lang) -> &'static str {
        pick(&TABLE_MODPACK_INFO, lang)
    }

    static TABLE_MODPACK_INFO: [&str; Lang::COUNT] = [
        "整合包信息",                  // zh_cn
        "整合包資訊",                  // zh_tw
        "Modpack情報",                 // ja_jp
        "모드팩 정보",                 // ko_kr
        "Modpack-Informationen",       // de_de
        "Informations sur le modpack", // fr_fr
        "Información del modpack",     // es_es
        "Informações do modpack",      // pt_br
        "О модпаке",                   // ru_ru
        "Mod paketi bilgisi",          // tr_tr
        "Informacje o modpacku",       // pl_pl
        "Modpack info",                // en_us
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

    pub fn upgrade() -> &'static str {
        pick(&TABLE_UPGRADE, active())
    }

    pub fn upgrade_in(lang: Lang) -> &'static str {
        pick(&TABLE_UPGRADE, lang)
    }

    static TABLE_UPGRADE: [&str; Lang::COUNT] = [
        "升级",          // zh_cn
        "升級",          // zh_tw
        "アップデート",  // ja_jp
        "업데이트",      // ko_kr
        "Aktualisieren", // de_de
        "Mettre à jour", // fr_fr
        "Actualizar",    // es_es
        "Atualizar",     // pt_br
        "Обновить",      // ru_ru
        "Güncelle",      // tr_tr
        "Zaktualizuj",   // pl_pl
        "Upgrade",       // en_us
    ];

    pub fn upgrade_to() -> &'static str {
        pick(&TABLE_UPGRADE_TO, active())
    }

    pub fn upgrade_to_in(lang: Lang) -> &'static str {
        pick(&TABLE_UPGRADE_TO, lang)
    }

    static TABLE_UPGRADE_TO: [&str; Lang::COUNT] = [
        "升级至 {}",             // zh_cn
        "升級至 {}",             // zh_tw
        "{} にアップデート",     // ja_jp
        "{}(으)로 업데이트",     // ko_kr
        "Auf {} aktualisieren",  // de_de
        "Mettre à jour vers {}", // fr_fr
        "Actualizar a {}",       // es_es
        "Atualizar para {}",     // pt_br
        "Обновить до {}",        // ru_ru
        "{} sürümüne güncelle",  // tr_tr
        "Zaktualizuj do {}",     // pl_pl
        "Upgrade to {}",         // en_us
    ];

    pub fn switch_version() -> &'static str {
        pick(&TABLE_SWITCH_VERSION, active())
    }

    pub fn switch_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_SWITCH_VERSION, lang)
    }

    static TABLE_SWITCH_VERSION: [&str; Lang::COUNT] = [
        "切换版本",           // zh_cn
        "切換版本",           // zh_tw
        "バージョン切替",     // ja_jp
        "버전 전환",          // ko_kr
        "Version wechseln",   // de_de
        "Changer de version", // fr_fr
        "Cambiar versión",    // es_es
        "Trocar versão",      // pt_br
        "Сменить версию",     // ru_ru
        "Sürüm değiştir",     // tr_tr
        "Zmień wersję",       // pl_pl
        "Switch version",     // en_us
    ];

    pub fn disable() -> &'static str {
        pick(&TABLE_DISABLE, active())
    }

    pub fn disable_in(lang: Lang) -> &'static str {
        pick(&TABLE_DISABLE, lang)
    }

    static TABLE_DISABLE: [&str; Lang::COUNT] = [
        "禁用",         // zh_cn
        "停用",         // zh_tw
        "無効化",       // ja_jp
        "비활성화",     // ko_kr
        "Deaktivieren", // de_de
        "Désactiver",   // fr_fr
        "Desactivar",   // es_es
        "Desativar",    // pt_br
        "Отключить",    // ru_ru
        "Devre dışı",   // tr_tr
        "Wyłącz",       // pl_pl
        "Disable",      // en_us
    ];

    pub fn enable() -> &'static str {
        pick(&TABLE_ENABLE, active())
    }

    pub fn enable_in(lang: Lang) -> &'static str {
        pick(&TABLE_ENABLE, lang)
    }

    static TABLE_ENABLE: [&str; Lang::COUNT] = [
        "启用",        // zh_cn
        "啟用",        // zh_tw
        "有効化",      // ja_jp
        "활성화",      // ko_kr
        "Aktivieren",  // de_de
        "Activer",     // fr_fr
        "Activar",     // es_es
        "Ativar",      // pt_br
        "Включить",    // ru_ru
        "Etkinleştir", // tr_tr
        "Włącz",       // pl_pl
        "Enable",      // en_us
    ];

    pub fn disabled_status() -> &'static str {
        pick(&TABLE_DISABLED_STATUS, active())
    }

    pub fn disabled_status_in(lang: Lang) -> &'static str {
        pick(&TABLE_DISABLED_STATUS, lang)
    }

    static TABLE_DISABLED_STATUS: [&str; Lang::COUNT] = [
        "已禁用",      // zh_cn
        "已停用",      // zh_tw
        "無効",        // ja_jp
        "비활성화됨",  // ko_kr
        "Deaktiviert", // de_de
        "Désactivé",   // fr_fr
        "Desactivado", // es_es
        "Desativado",  // pt_br
        "Отключен",    // ru_ru
        "Devre dışı",  // tr_tr
        "Wyłączony",   // pl_pl
        "Disabled",    // en_us
    ];

    pub fn installed_status() -> &'static str {
        pick(&TABLE_INSTALLED_STATUS, active())
    }

    pub fn installed_status_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALLED_STATUS, lang)
    }

    static TABLE_INSTALLED_STATUS: [&str; Lang::COUNT] = [
        "已安装",           // zh_cn
        "已安裝",           // zh_tw
        "インストール済み", // ja_jp
        "설치됨",           // ko_kr
        "Installiert",      // de_de
        "Installé",         // fr_fr
        "Instalado",        // es_es
        "Instalado",        // pt_br
        "Установлено",      // ru_ru
        "Kurulu",           // tr_tr
        "Zainstalowano",    // pl_pl
        "Installed",        // en_us
    ];

    pub fn update_available() -> &'static str {
        pick(&TABLE_UPDATE_AVAILABLE, active())
    }

    pub fn update_available_in(lang: Lang) -> &'static str {
        pick(&TABLE_UPDATE_AVAILABLE, lang)
    }

    static TABLE_UPDATE_AVAILABLE: [&str; Lang::COUNT] = [
        "有可用更新",               // zh_cn
        "有可用更新",               // zh_tw
        "アップデートあり",         // ja_jp
        "업데이트 가능",            // ko_kr
        "Update verfügbar",         // de_de
        "Mise à jour disponible",   // fr_fr
        "Actualización disponible", // es_es
        "Atualização disponível",   // pt_br
        "Доступно обновление",      // ru_ru
        "Güncelleme mevcut",        // tr_tr
        "Dostępna aktualizacja",    // pl_pl
        "Update available",         // en_us
    ];

    pub fn open_folder() -> &'static str {
        pick(&TABLE_OPEN_FOLDER, active())
    }

    pub fn open_folder_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_FOLDER, lang)
    }

    static TABLE_OPEN_FOLDER: [&str; Lang::COUNT] = [
        "打开所在文件夹",    // zh_cn
        "開啟所在資料夾",    // zh_tw
        "フォルダを開く",    // ja_jp
        "폴더 열기",         // ko_kr
        "Ordner öffnen",     // de_de
        "Ouvrir le dossier", // fr_fr
        "Abrir carpeta",     // es_es
        "Abrir pasta",       // pt_br
        "Открыть папку",     // ru_ru
        "Klasörü aç",        // tr_tr
        "Otwórz folder",     // pl_pl
        "Open folder",       // en_us
    ];

    pub fn local_mod_hint() -> &'static str {
        pick(&TABLE_LOCAL_MOD_HINT, active())
    }

    pub fn local_mod_hint_in(lang: Lang) -> &'static str {
        pick(&TABLE_LOCAL_MOD_HINT, lang)
    }

    static TABLE_LOCAL_MOD_HINT: [&str; Lang::COUNT] = [
        "本地模组文件（未关联到 Modrinth 或 CurseForge）", // zh_cn
        "本地模組檔案（未關聯至 Modrinth 或 CurseForge）", // zh_tw
        "ローカルModファイル（Modrinth・CurseForge未連携）", // ja_jp
        "로컬 모드 파일 (Modrinth 또는 CurseForge와 연결되지 않음)", // ko_kr
        "Lokale Mod-Datei (nicht mit Modrinth oder CurseForge verknüpft)", // de_de
        "Fichier de mod local (non lié à Modrinth ou CurseForge)", // fr_fr
        "Archivo de mod local (sin vínculo con Modrinth o CurseForge)", // es_es
        "Arquivo de mod local (não vinculado ao Modrinth ou CurseForge)", // pt_br
        "Локальный файл мода (не связан с Modrinth или CurseForge)", // ru_ru
        "Yerel mod dosyası (Modrinth veya CurseForge ile eşleşmedi)", // tr_tr
        "Lokalny plik moda (niepowiązany z Modrinth ani CurseForge)", // pl_pl
        "Local mod file (not linked to Modrinth or CurseForge)", // en_us
    ];

    pub fn open_on_modrinth() -> &'static str {
        pick(&TABLE_OPEN_ON_MODRINTH, active())
    }

    pub fn open_on_modrinth_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_ON_MODRINTH, lang)
    }

    static TABLE_OPEN_ON_MODRINTH: [&str; Lang::COUNT] = [
        "在 Modrinth 中打开",  // zh_cn
        "在 Modrinth 中開啟",  // zh_tw
        "Modrinthで開く",      // ja_jp
        "Modrinth에서 열기",   // ko_kr
        "Auf Modrinth öffnen", // de_de
        "Ouvrir sur Modrinth", // fr_fr
        "Abrir en Modrinth",   // es_es
        "Abrir no Modrinth",   // pt_br
        "Открыть на Modrinth", // ru_ru
        "Modrinth'te aç",      // tr_tr
        "Otwórz na Modrinth",  // pl_pl
        "Open on Modrinth",    // en_us
    ];

    pub fn open_on_curseforge() -> &'static str {
        pick(&TABLE_OPEN_ON_CURSEFORGE, active())
    }

    pub fn open_on_curseforge_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_ON_CURSEFORGE, lang)
    }

    static TABLE_OPEN_ON_CURSEFORGE: [&str; Lang::COUNT] = [
        "在 CurseForge 中打开",  // zh_cn
        "在 CurseForge 中開啟",  // zh_tw
        "CurseForgeで開く",      // ja_jp
        "CurseForge에서 열기",   // ko_kr
        "Auf CurseForge öffnen", // de_de
        "Ouvrir sur CurseForge", // fr_fr
        "Abrir en CurseForge",   // es_es
        "Abrir no CurseForge",   // pt_br
        "Открыть на CurseForge", // ru_ru
        "CurseForge'da aç",      // tr_tr
        "Otwórz na CurseForge",  // pl_pl
        "Open on CurseForge",    // en_us
    ];
}

/// VersionPicker modal strings.
pub mod version_picker {
    use super::super::{Lang, active, pick};

    pub fn select_version() -> &'static str {
        pick(&TABLE_SELECT_VERSION, active())
    }

    pub fn select_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_SELECT_VERSION, lang)
    }

    static TABLE_SELECT_VERSION: [&str; Lang::COUNT] = [
        "选择版本",            // zh_cn
        "選擇版本",            // zh_tw
        "バージョンを選択",    // ja_jp
        "버전 선택",           // ko_kr
        "Version auswählen",   // de_de
        "Choisir une version", // fr_fr
        "Seleccionar versión", // es_es
        "Selecionar versão",   // pt_br
        "Выбор версии",        // ru_ru
        "Sürüm seç",           // tr_tr
        "Wybierz wersję",      // pl_pl
        "Select version",      // en_us
    ];

    pub fn switch_version() -> &'static str {
        pick(&TABLE_SWITCH_VERSION, active())
    }

    pub fn switch_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_SWITCH_VERSION, lang)
    }

    static TABLE_SWITCH_VERSION: [&str; Lang::COUNT] = [
        "切换版本",           // zh_cn
        "切換版本",           // zh_tw
        "バージョンを切替",   // ja_jp
        "버전 전환",          // ko_kr
        "Version wechseln",   // de_de
        "Changer de version", // fr_fr
        "Cambiar versión",    // es_es
        "Trocar versão",      // pt_br
        "Сменить версию",     // ru_ru
        "Sürüm değiştir",     // tr_tr
        "Zmień wersję",       // pl_pl
        "Switch version",     // en_us
    ];

    pub fn search_versions() -> &'static str {
        pick(&TABLE_SEARCH_VERSIONS, active())
    }

    pub fn search_versions_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_VERSIONS, lang)
    }

    static TABLE_SEARCH_VERSIONS: [&str; Lang::COUNT] = [
        "搜索版本号、文件名或游戏版本...",                // zh_cn
        "搜尋版本號、檔案名稱或遊戲版本...",              // zh_tw
        "バージョン、ファイル名、MCバージョンを検索...",  // ja_jp
        "버전, 파일 이름 또는 게임 버전 검색...",         // ko_kr
        "Version, Datei oder Spielversion suchen...",     // de_de
        "Rechercher une version, un fichier...",          // fr_fr
        "Buscar versión, archivo o versión de juego...",  // es_es
        "Pesquisar versão, arquivo ou versão do jogo...", // pt_br
        "Поиск версии, файла или версии игры...",         // ru_ru
        "Sürüm, dosya veya oyun sürümü ara...",           // tr_tr
        "Szukaj wersji, pliku lub wersji gry...",         // pl_pl
        "Search version, file, or game version...",       // en_us
    ];

    pub fn channel_all() -> &'static str {
        pick(&TABLE_CHANNEL_ALL, active())
    }

    pub fn channel_all_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHANNEL_ALL, lang)
    }

    static TABLE_CHANNEL_ALL: [&str; Lang::COUNT] = [
        "全部",      // zh_cn
        "全部",      // zh_tw
        "すべて",    // ja_jp
        "전체",      // ko_kr
        "Alle",      // de_de
        "Toutes",    // fr_fr
        "Todas",     // es_es
        "Todas",     // pt_br
        "Все",       // ru_ru
        "Tümü",      // tr_tr
        "Wszystkie", // pl_pl
        "All",       // en_us
    ];

    pub fn channel_release() -> &'static str {
        pick(&TABLE_CHANNEL_RELEASE, active())
    }

    pub fn channel_release_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHANNEL_RELEASE, lang)
    }

    static TABLE_CHANNEL_RELEASE: [&str; Lang::COUNT] = [
        "正式版",   // zh_cn
        "正式版",   // zh_tw
        "リリース", // ja_jp
        "정식",     // ko_kr
        "Release",  // de_de
        "Release",  // fr_fr
        "Estable",  // es_es
        "Estável",  // pt_br
        "Релиз",    // ru_ru
        "Kararlı",  // tr_tr
        "Stabilna", // pl_pl
        "Release",  // en_us
    ];

    pub fn channel_beta() -> &'static str {
        pick(&TABLE_CHANNEL_BETA, active())
    }

    pub fn channel_beta_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHANNEL_BETA, lang)
    }

    static TABLE_CHANNEL_BETA: [&str; Lang::COUNT] = [
        "测试版", // zh_cn
        "測試版", // zh_tw
        "ベータ", // ja_jp
        "베타",   // ko_kr
        "Beta",   // de_de
        "Bêta",   // fr_fr
        "Beta",   // es_es
        "Beta",   // pt_br
        "Бета",   // ru_ru
        "Beta",   // tr_tr
        "Beta",   // pl_pl
        "Beta",   // en_us
    ];

    pub fn channel_alpha() -> &'static str {
        pick(&TABLE_CHANNEL_ALPHA, active())
    }

    pub fn channel_alpha_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHANNEL_ALPHA, lang)
    }

    static TABLE_CHANNEL_ALPHA: [&str; Lang::COUNT] = [
        "内测版",   // zh_cn
        "內測版",   // zh_tw
        "アルファ", // ja_jp
        "알파",     // ko_kr
        "Alpha",    // de_de
        "Alpha",    // fr_fr
        "Alfa",     // es_es
        "Alfa",     // pt_br
        "Альфа",    // ru_ru
        "Alfa",     // tr_tr
        "Alfa",     // pl_pl
        "Alpha",    // en_us
    ];

    pub fn compatible_only() -> &'static str {
        pick(&TABLE_COMPATIBLE_ONLY, active())
    }

    pub fn compatible_only_in(lang: Lang) -> &'static str {
        pick(&TABLE_COMPATIBLE_ONLY, lang)
    }

    static TABLE_COMPATIBLE_ONLY: [&str; Lang::COUNT] = [
        "仅显示兼容版本",         // zh_cn
        "僅顯示相容版本",         // zh_tw
        "互換バージョンのみ",     // ja_jp
        "호환 버전만 표시",       // ko_kr
        "Nur kompatible",         // de_de
        "Compatibles uniquement", // fr_fr
        "Solo compatibles",       // es_es
        "Apenas compatíveis",     // pt_br
        "Только совместимые",     // ru_ru
        "Yalnızca uyumlular",     // tr_tr
        "Tylko zgodne",           // pl_pl
        "Compatible only",        // en_us
    ];

    pub fn versions_count() -> &'static str {
        pick(&TABLE_VERSIONS_COUNT, active())
    }

    pub fn versions_count_in(lang: Lang) -> &'static str {
        pick(&TABLE_VERSIONS_COUNT, lang)
    }

    static TABLE_VERSIONS_COUNT: [&str; Lang::COUNT] = [
        "{} 个版本",    // zh_cn
        "{} 個版本",    // zh_tw
        "{} 件",        // ja_jp
        "{}개 버전",    // ko_kr
        "{} Versionen", // de_de
        "{} versions",  // fr_fr
        "{} versiones", // es_es
        "{} versões",   // pt_br
        "{} версий",    // ru_ru
        "{} sürüm",     // tr_tr
        "Wersje: {}",   // pl_pl
        "{} versions",  // en_us
    ];

    pub fn loading_versions() -> &'static str {
        pick(&TABLE_LOADING_VERSIONS, active())
    }

    pub fn loading_versions_in(lang: Lang) -> &'static str {
        pick(&TABLE_LOADING_VERSIONS, lang)
    }

    static TABLE_LOADING_VERSIONS: [&str; Lang::COUNT] = [
        "正在加载版本列表...",           // zh_cn
        "正在載入版本列表...",           // zh_tw
        "バージョン一覧を読み込み中...", // ja_jp
        "버전 목록을 불러오는 중...",    // ko_kr
        "Versionen werden geladen...",   // de_de
        "Chargement des versions...",    // fr_fr
        "Cargando versiones...",         // es_es
        "Carregando versões...",         // pt_br
        "Загрузка списка версий...",     // ru_ru
        "Sürümler yükleniyor...",        // tr_tr
        "Wczytywanie wersji...",         // pl_pl
        "Loading versions...",           // en_us
    ];

    pub fn failed_to_load() -> &'static str {
        pick(&TABLE_FAILED_TO_LOAD, active())
    }

    pub fn failed_to_load_in(lang: Lang) -> &'static str {
        pick(&TABLE_FAILED_TO_LOAD, lang)
    }

    static TABLE_FAILED_TO_LOAD: [&str; Lang::COUNT] = [
        "无法加载版本列表",                       // zh_cn
        "無法載入版本列表",                       // zh_tw
        "バージョンの読み込みに失敗しました",     // ja_jp
        "버전 목록을 불러오지 못했습니다",        // ko_kr
        "Versionen konnten nicht geladen werden", // de_de
        "Échec du chargement des versions",       // fr_fr
        "No se pudieron cargar las versiones",    // es_es
        "Falha ao carregar versões",              // pt_br
        "Не удалось загрузить версии",            // ru_ru
        "Sürümler yüklenemedi",                   // tr_tr
        "Nie udało się wczytać wersji",           // pl_pl
        "Failed to load versions",                // en_us
    ];

    pub fn retry() -> &'static str {
        pick(&TABLE_RETRY, active())
    }

    pub fn retry_in(lang: Lang) -> &'static str {
        pick(&TABLE_RETRY, lang)
    }

    static TABLE_RETRY: [&str; Lang::COUNT] = [
        "重试",             // zh_cn
        "重試",             // zh_tw
        "再試行",           // ja_jp
        "다시 시도",        // ko_kr
        "Erneut versuchen", // de_de
        "Réessayer",        // fr_fr
        "Reintentar",       // es_es
        "Tentar novamente", // pt_br
        "Повторить",        // ru_ru
        "Yeniden dene",     // tr_tr
        "Ponów",            // pl_pl
        "Retry",            // en_us
    ];

    pub fn no_compatible_versions() -> &'static str {
        pick(&TABLE_NO_COMPATIBLE_VERSIONS, active())
    }

    pub fn no_compatible_versions_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_COMPATIBLE_VERSIONS, lang)
    }

    static TABLE_NO_COMPATIBLE_VERSIONS: [&str; Lang::COUNT] = [
        "没有与当前实例兼容的版本",                               // zh_cn
        "沒有與目前實例相容的版本",                               // zh_tw
        "現在のインスタンスと互換性のあるバージョンがありません", // ja_jp
        "현재 인스턴스와 호환되는 버전이 없습니다",               // ko_kr
        "Keine kompatiblen Versionen für diese Instanz",          // de_de
        "Aucune version compatible avec cette instance",          // fr_fr
        "No hay versiones compatibles con esta instancia",        // es_es
        "Nenhuma versão compatível com esta instância",           // pt_br
        "Нет версий, совместимых с этим экземпляром",             // ru_ru
        "Bu örnek için uyumlu sürüm bulunamadı",                  // tr_tr
        "Brak wersji zgodnych z tą instancją",                    // pl_pl
        "No versions compatible with the current instance",       // en_us
    ];

    pub fn no_matching_versions() -> &'static str {
        pick(&TABLE_NO_MATCHING_VERSIONS, active())
    }

    pub fn no_matching_versions_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_MATCHING_VERSIONS, lang)
    }

    static TABLE_NO_MATCHING_VERSIONS: [&str; Lang::COUNT] = [
        "未找到匹配的版本",                   // zh_cn
        "未找到符合的版本",                   // zh_tw
        "一致するバージョンが見つかりません", // ja_jp
        "일치하는 버전을 찾을 수 없습니다",   // ko_kr
        "Keine passenden Versionen gefunden", // de_de
        "Aucune version correspondante",      // fr_fr
        "No se encontraron versiones",        // es_es
        "Nenhuma versão encontrada",          // pt_br
        "Подходящие версии не найдены",       // ru_ru
        "Eşleşen sürüm bulunamadı",           // tr_tr
        "Nie znaleziono pasujących wersji",   // pl_pl
        "No matching versions found",         // en_us
    ];

    pub fn show_all_versions() -> &'static str {
        pick(&TABLE_SHOW_ALL_VERSIONS, active())
    }

    pub fn show_all_versions_in(lang: Lang) -> &'static str {
        pick(&TABLE_SHOW_ALL_VERSIONS, lang)
    }

    static TABLE_SHOW_ALL_VERSIONS: [&str; Lang::COUNT] = [
        "显示全部版本",                 // zh_cn
        "顯示全部版本",                 // zh_tw
        "すべてのバージョンを表示",     // ja_jp
        "모든 버전 표시",               // ko_kr
        "Alle Versionen anzeigen",      // de_de
        "Afficher toutes les versions", // fr_fr
        "Mostrar todas las versiones",  // es_es
        "Mostrar todas as versões",     // pt_br
        "Показать все версии",          // ru_ru
        "Tüm sürümleri göster",         // tr_tr
        "Pokaż wszystkie wersje",       // pl_pl
        "Show all versions",            // en_us
    ];

    pub fn clear_search() -> &'static str {
        pick(&TABLE_CLEAR_SEARCH, active())
    }

    pub fn clear_search_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLEAR_SEARCH, lang)
    }

    static TABLE_CLEAR_SEARCH: [&str; Lang::COUNT] = [
        "清除筛选",            // zh_cn
        "清除篩選",            // zh_tw
        "フィルターをクリア",  // ja_jp
        "필터 초기화",         // ko_kr
        "Filter zurücksetzen", // de_de
        "Effacer les filtres", // fr_fr
        "Limpiar filtros",     // es_es
        "Limpar filtros",      // pt_br
        "Сбросить фильтры",    // ru_ru
        "Filtreleri temizle",  // tr_tr
        "Wyczyść filtry",      // pl_pl
        "Clear filters",       // en_us
    ];

    pub fn current_badge() -> &'static str {
        pick(&TABLE_CURRENT_BADGE, active())
    }

    pub fn current_badge_in(lang: Lang) -> &'static str {
        pick(&TABLE_CURRENT_BADGE, lang)
    }

    static TABLE_CURRENT_BADGE: [&str; Lang::COUNT] = [
        "当前",    // zh_cn
        "目前",    // zh_tw
        "現在",    // ja_jp
        "현재",    // ko_kr
        "Aktuell", // de_de
        "Actuel",  // fr_fr
        "Actual",  // es_es
        "Atual",   // pt_br
        "Текущая", // ru_ru
        "Mevcut",  // tr_tr
        "Obecna",  // pl_pl
        "Current", // en_us
    ];

    pub fn recommended_badge() -> &'static str {
        pick(&TABLE_RECOMMENDED_BADGE, active())
    }

    pub fn recommended_badge_in(lang: Lang) -> &'static str {
        pick(&TABLE_RECOMMENDED_BADGE, lang)
    }

    static TABLE_RECOMMENDED_BADGE: [&str; Lang::COUNT] = [
        "推荐",          // zh_cn
        "推薦",          // zh_tw
        "推奨",          // ja_jp
        "추천",          // ko_kr
        "Empfohlen",     // de_de
        "Recommandé",    // fr_fr
        "Recomendado",   // es_es
        "Recomendado",   // pt_br
        "Рекомендуемая", // ru_ru
        "Önerilen",      // tr_tr
        "Zalecana",      // pl_pl
        "Recommended",   // en_us
    ];

    pub fn incompatible_badge() -> &'static str {
        pick(&TABLE_INCOMPATIBLE_BADGE, active())
    }

    pub fn incompatible_badge_in(lang: Lang) -> &'static str {
        pick(&TABLE_INCOMPATIBLE_BADGE, lang)
    }

    static TABLE_INCOMPATIBLE_BADGE: [&str; Lang::COUNT] = [
        "不兼容",       // zh_cn
        "不相容",       // zh_tw
        "非互換",       // ja_jp
        "호환 안 됨",   // ko_kr
        "Inkompatibel", // de_de
        "Incompatible", // fr_fr
        "Incompatible", // es_es
        "Incompatível", // pt_br
        "Несовместима", // ru_ru
        "Uyumsuz",      // tr_tr
        "Niezgodna",    // pl_pl
        "Incompatible", // en_us
    ];

    pub fn incompatible_warning() -> &'static str {
        pick(&TABLE_INCOMPATIBLE_WARNING, active())
    }

    pub fn incompatible_warning_in(lang: Lang) -> &'static str {
        pick(&TABLE_INCOMPATIBLE_WARNING, lang)
    }

    static TABLE_INCOMPATIBLE_WARNING: [&str; Lang::COUNT] = [
        "此版本可能与当前实例不兼容",                                   // zh_cn
        "此版本可能與目前實例不相容",                                   // zh_tw
        "このバージョンは現在のインスタンスと非互換の可能性があります", // ja_jp
        "이 버전은 현재 인스턴스와 호환되지 않을 수 있습니다",          // ko_kr
        "Möglicherweise nicht mit der aktuellen Instanz kompatibel",    // de_de
        "Peut ne pas être compatible avec l'instance actuelle",         // fr_fr
        "Puede no ser compatible con la instancia actual",              // es_es
        "Pode não ser compatível com a instância atual",                // pt_br
        "Может быть несовместима с текущим экземпляром",                // ru_ru
        "Bu sürüm mevcut örnekle uyumlu olmayabilir",                   // tr_tr
        "Może nie być zgodna z bieżącą instancją",                      // pl_pl
        "May not be compatible with the current instance",              // en_us
    ];

    pub fn already_installed_hint() -> &'static str {
        pick(&TABLE_ALREADY_INSTALLED_HINT, active())
    }

    pub fn already_installed_hint_in(lang: Lang) -> &'static str {
        pick(&TABLE_ALREADY_INSTALLED_HINT, lang)
    }

    static TABLE_ALREADY_INSTALLED_HINT: [&str; Lang::COUNT] = [
        "此版本当前已安装",                      // zh_cn
        "此版本目前已安裝",                      // zh_tw
        "このバージョンはインストール済みです",  // ja_jp
        "이 버전은 이미 설치되어 있습니다",      // ko_kr
        "Diese Version ist bereits installiert", // de_de
        "Cette version est déjà installée",      // fr_fr
        "Esta versión ya está instalada",        // es_es
        "Esta versão já está instalada",         // pt_br
        "Эта версия уже установлена",            // ru_ru
        "Bu sürüm zaten kurulu",                 // tr_tr
        "Ta wersja jest już zainstalowana",      // pl_pl
        "This version is currently installed",   // en_us
    ];

    pub fn select_a_version_hint() -> &'static str {
        pick(&TABLE_SELECT_A_VERSION_HINT, active())
    }

    pub fn select_a_version_hint_in(lang: Lang) -> &'static str {
        pick(&TABLE_SELECT_A_VERSION_HINT, lang)
    }

    static TABLE_SELECT_A_VERSION_HINT: [&str; Lang::COUNT] = [
        "请选择要下载的版本",               // zh_cn
        "請選擇要下載的版本",               // zh_tw
        "バージョンを選択してください",     // ja_jp
        "버전을 선택하세요",                // ko_kr
        "Bitte eine Version auswählen",     // de_de
        "Sélectionnez une version",         // fr_fr
        "Selecciona una versión",           // es_es
        "Selecione uma versão",             // pt_br
        "Выберите версию для продолжения",  // ru_ru
        "Devam etmek için bir sürüm seçin", // tr_tr
        "Wybierz wersję, aby kontynuować",  // pl_pl
        "Select a version to continue",     // en_us
    ];

    pub fn switch_action() -> &'static str {
        pick(&TABLE_SWITCH_ACTION, active())
    }

    pub fn switch_action_in(lang: Lang) -> &'static str {
        pick(&TABLE_SWITCH_ACTION, lang)
    }

    static TABLE_SWITCH_ACTION: [&str; Lang::COUNT] = [
        "切换至此版本",           // zh_cn
        "切換至此版本",           // zh_tw
        "このバージョンに切替",   // ja_jp
        "이 버전으로 전환",       // ko_kr
        "Zu Version wechseln",    // de_de
        "Basculer",               // fr_fr
        "Cambiar a esta versión", // es_es
        "Trocar versão",          // pt_br
        "Переключиться",          // ru_ru
        "Bu sürüme geç",          // tr_tr
        "Przełącz wersję",        // pl_pl
        "Switch version",         // en_us
    ];

    pub fn download_action() -> &'static str {
        pick(&TABLE_DOWNLOAD_ACTION, active())
    }

    pub fn download_action_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOAD_ACTION, lang)
    }

    static TABLE_DOWNLOAD_ACTION: [&str; Lang::COUNT] = [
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

    pub fn incompatible_confirm_title() -> &'static str {
        pick(&TABLE_INCOMPATIBLE_CONFIRM_TITLE, active())
    }

    pub fn incompatible_confirm_title_in(lang: Lang) -> &'static str {
        pick(&TABLE_INCOMPATIBLE_CONFIRM_TITLE, lang)
    }

    static TABLE_INCOMPATIBLE_CONFIRM_TITLE: [&str; Lang::COUNT] = [
        "版本可能不兼容",       // zh_cn
        "版本可能不相容",       // zh_tw
        "非互換のバージョン",   // ja_jp
        "호환되지 않는 버전",   // ko_kr
        "Inkompatible Version", // de_de
        "Version incompatible", // fr_fr
        "Versión incompatible", // es_es
        "Versão incompatível",  // pt_br
        "Несовместимая версия", // ru_ru
        "Uyumsuz sürüm",        // tr_tr
        "Niezgodna wersja",     // pl_pl
        "Incompatible version", // en_us
    ];

    pub fn incompatible_confirm_body() -> &'static str {
        pick(&TABLE_INCOMPATIBLE_CONFIRM_BODY, active())
    }

    pub fn incompatible_confirm_body_in(lang: Lang) -> &'static str {
        pick(&TABLE_INCOMPATIBLE_CONFIRM_BODY, lang)
    }

    static TABLE_INCOMPATIBLE_CONFIRM_BODY: [&str; Lang::COUNT] = [
        "「{}」可能与当前实例（{}）不兼容，确定要继续下载吗？", // zh_cn
        "「{}」可能與目前實例（{}）不相容，確定要繼續下載嗎？", // zh_tw
        "「{}」は現在のインスタンス（{}）と互換性がない可能性があります。このまま続行しますか？", // ja_jp
        "\"{}\"은(는) 현재 인스턴스({})와 호환되지 않을 수 있습니다. 계속하시겠습니까?", // ko_kr
        "„{}“ ist möglicherweise nicht mit der aktuellen Instanz ({}) kompatibel. Trotzdem fortfahren?", // de_de
        "« {} » peut ne pas être compatible avec l'instance actuelle ({}). Continuer quand même ?", // fr_fr
        "«{}» puede no ser compatible con la instancia actual ({}). ¿Continuar de todos modos?", // es_es
        "\"{}\" pode não ser compatível com a instância atual ({}). Continuar mesmo assim?", // pt_br
        "«{}» может быть несовместима с текущим экземпляром ({}). Всё равно продолжить?", // ru_ru
        "\"{}\" mevcut örnekle ({}) uyumlu olmayabilir. Yine de devam edilsin mi?",       // tr_tr
        "„{}” może nie być zgodna z bieżącą instancją ({}). Kontynuować mimo to?",        // pl_pl
        "\"{}\" may not be compatible with the current instance ({}). Continue anyway?",  // en_us
    ];

    pub fn incompatible_confirm_body_plain() -> &'static str {
        pick(&TABLE_INCOMPATIBLE_CONFIRM_BODY_PLAIN, active())
    }

    pub fn incompatible_confirm_body_plain_in(lang: Lang) -> &'static str {
        pick(&TABLE_INCOMPATIBLE_CONFIRM_BODY_PLAIN, lang)
    }

    static TABLE_INCOMPATIBLE_CONFIRM_BODY_PLAIN: [&str; Lang::COUNT] = [
        "「{}」可能与当前实例不兼容，确定要继续下载吗？", // zh_cn
        "「{}」可能與目前實例不相容，確定要繼續下載嗎？", // zh_tw
        "「{}」は現在のインスタンスと互換性がない可能性があります。このまま続行しますか？", // ja_jp
        "\"{}\"은(는) 현재 인스턴스와 호환되지 않을 수 있습니다. 계속하시겠습니까?", // ko_kr
        "„{}“ ist möglicherweise nicht mit der aktuellen Instanz kompatibel. Trotzdem fortfahren?", // de_de
        "« {} » peut ne pas être compatible avec l'instance actuelle. Continuer quand même ?", // fr_fr
        "«{}» puede no ser compatible con la instancia actual. ¿Continuar de todos modos?", // es_es
        "\"{}\" pode não ser compatível com a instância atual. Continuar mesmo assim?",     // pt_br
        "«{}» может быть несовместима с текущим экземпляром. Всё равно продолжить?",        // ru_ru
        "\"{}\" mevcut örnekle uyumlu olmayabilir. Yine de devam edilsin mi?",              // tr_tr
        "„{}” może nie być zgodna z bieżącą instancją. Kontynuować mimo to?",               // pl_pl
        "\"{}\" may not be compatible with the current instance. Continue anyway?",         // en_us
    ];

    pub fn incompatible_confirm_continue() -> &'static str {
        pick(&TABLE_INCOMPATIBLE_CONFIRM_CONTINUE, active())
    }

    pub fn incompatible_confirm_continue_in(lang: Lang) -> &'static str {
        pick(&TABLE_INCOMPATIBLE_CONFIRM_CONTINUE, lang)
    }

    static TABLE_INCOMPATIBLE_CONFIRM_CONTINUE: [&str; Lang::COUNT] = [
        "仍要继续",                 // zh_cn
        "仍要繼續",                 // zh_tw
        "このまま続行",             // ja_jp
        "계속 진행",                // ko_kr
        "Trotzdem fortfahren",      // de_de
        "Continuer quand même",     // fr_fr
        "Continuar de todos modos", // es_es
        "Continuar mesmo assim",    // pt_br
        "Всё равно продолжить",     // ru_ru
        "Yine de devam et",         // tr_tr
        "Kontynuuj mimo to",        // pl_pl
        "Continue anyway",          // en_us
    ];
}
