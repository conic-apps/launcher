// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The news browser

/// NewsBannerCard strings.
pub mod news_banner_card {
    use super::super::{Lang, active, pick};

    pub fn view_in_browser() -> &'static str {
        pick(&TABLE_VIEW_IN_BROWSER, active())
    }

    pub fn view_in_browser_in(lang: Lang) -> &'static str {
        pick(&TABLE_VIEW_IN_BROWSER, lang)
    }

    static TABLE_VIEW_IN_BROWSER: [&str; Lang::COUNT] = [
        "在浏览器中查看",            // zh_cn
        "在瀏覽器中檢視",            // zh_tw
        "ブラウザで開く",            // ja_jp
        "브라우저에서 열기",         // ko_kr
        "Im Browser öffnen",         // de_de
        "Ouvrir dans le navigateur", // fr_fr
        "Abrir en el navegador",     // es_es
        "Abrir no navegador",        // pt_br
        "Открыть в браузере",        // ru_ru
        "Tarayıcıda aç",             // tr_tr
        "Otwórz w przeglądarce",     // pl_pl
        "View in browser",           // en_us
    ];
}

/// NewsListPanel strings.
pub mod news_list_panel {
    use super::super::{Lang, active, pick};

    pub fn news() -> &'static str {
        pick(&TABLE_NEWS, active())
    }

    pub fn news_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEWS, lang)
    }

    static TABLE_NEWS: [&str; Lang::COUNT] = [
        "新闻",        // zh_cn
        "新聞",        // zh_tw
        "ニュース",    // ja_jp
        "뉴스",        // ko_kr
        "Neuigkeiten", // de_de
        "Actualités",  // fr_fr
        "Noticias",    // es_es
        "Notícias",    // pt_br
        "Новости",     // ru_ru
        "Haberler",    // tr_tr
        "Nowości",     // pl_pl
        "News",        // en_us
    ];

    pub fn try_adjusting_the_filters_or_search_again() -> &'static str {
        pick(&TABLE_TRY_ADJUSTING_THE_FILTERS_OR_SEARCH_AGAIN, active())
    }

    pub fn try_adjusting_the_filters_or_search_again_in(lang: Lang) -> &'static str {
        pick(&TABLE_TRY_ADJUSTING_THE_FILTERS_OR_SEARCH_AGAIN, lang)
    }

    static TABLE_TRY_ADJUSTING_THE_FILTERS_OR_SEARCH_AGAIN: [&str; Lang::COUNT] = [
        "尝试调整筛选条件或重新搜索",                               // zh_cn
        "嘗試調整篩選條件或重新搜尋",                               // zh_tw
        "フィルターを調整するか、もう一度検索してください",         // ja_jp
        "필터를 조정하거나 다시 검색해 보세요",                     // ko_kr
        "Passe die Filter an oder suche erneut",                    // de_de
        "Essayez d'ajuster les filtres ou de rechercher à nouveau", // fr_fr
        "Prueba a ajustar los filtros o buscar de nuevo",           // es_es
        "Tente ajustar os filtros ou pesquisar novamente",          // pt_br
        "Попробуйте изменить фильтры или выполнить поиск ещё раз",  // ru_ru
        "Filtreleri ayarlamayı veya yeniden aramayı deneyin",       // tr_tr
        "Spróbuj dostosować filtry lub wyszukać ponownie",          // pl_pl
        "Try adjusting the filters or search again",                // en_us
    ];

    pub fn changelogs() -> &'static str {
        pick(&TABLE_CHANGELOGS, active())
    }

    pub fn changelogs_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHANGELOGS, lang)
    }

    static TABLE_CHANGELOGS: [&str; Lang::COUNT] = [
        "Changelogs", // zh_cn
        "Changelogs", // zh_tw
        "Changelogs", // ja_jp
        "Changelogs", // ko_kr
        "Changelogs", // de_de
        "Changelogs", // fr_fr
        "Changelogs", // es_es
        "Changelogs", // pt_br
        "Changelogs", // ru_ru
        "Changelogs", // tr_tr
        "Changelogs", // pl_pl
        "Changelogs", // en_us
    ];
}

/// NewsText strings.
pub mod news_text {
    use super::super::{Lang, active, pick};

    pub fn all() -> &'static str {
        pick(&TABLE_ALL, active())
    }

    pub fn all_in(lang: Lang) -> &'static str {
        pick(&TABLE_ALL, lang)
    }

    static TABLE_ALL: [&str; Lang::COUNT] = [
        "全部",      // zh_cn
        "全部",      // zh_tw
        "すべて",    // ja_jp
        "전체",      // ko_kr
        "Alle",      // de_de
        "Tous",      // fr_fr
        "Todos",     // es_es
        "Todos",     // pt_br
        "Все",       // ru_ru
        "Tümü",      // tr_tr
        "Wszystkie", // pl_pl
        "All",       // en_us
    ];

    pub fn apr() -> &'static str {
        pick(&TABLE_APR, active())
    }

    pub fn apr_in(lang: Lang) -> &'static str {
        pick(&TABLE_APR, lang)
    }

    static TABLE_APR: [&str; Lang::COUNT] = [
        "4月",  // zh_cn
        "4月",  // zh_tw
        "4月",  // ja_jp
        "4월",  // ko_kr
        "Apr",  // de_de
        "avr.", // fr_fr
        "abr",  // es_es
        "abr",  // pt_br
        "апр",  // ru_ru
        "Nis",  // tr_tr
        "kwi",  // pl_pl
        "Apr",  // en_us
    ];

    pub fn aug() -> &'static str {
        pick(&TABLE_AUG, active())
    }

    pub fn aug_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUG, lang)
    }

    static TABLE_AUG: [&str; Lang::COUNT] = [
        "8月",  // zh_cn
        "8月",  // zh_tw
        "8月",  // ja_jp
        "8월",  // ko_kr
        "Aug",  // de_de
        "août", // fr_fr
        "ago",  // es_es
        "ago",  // pt_br
        "авг",  // ru_ru
        "Ağu",  // tr_tr
        "sie",  // pl_pl
        "Aug",  // en_us
    ];

    pub fn changelogs() -> &'static str {
        pick(&TABLE_CHANGELOGS, active())
    }

    pub fn changelogs_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHANGELOGS, lang)
    }

    static TABLE_CHANGELOGS: [&str; Lang::COUNT] = [
        "Changelogs", // zh_cn
        "Changelogs", // zh_tw
        "Changelogs", // ja_jp
        "Changelogs", // ko_kr
        "Changelogs", // de_de
        "Changelogs", // fr_fr
        "Changelogs", // es_es
        "Changelogs", // pt_br
        "Changelogs", // ru_ru
        "Changelogs", // tr_tr
        "Changelogs", // pl_pl
        "Changelogs", // en_us
    ];

    pub fn dec() -> &'static str {
        pick(&TABLE_DEC, active())
    }

    pub fn dec_in(lang: Lang) -> &'static str {
        pick(&TABLE_DEC, lang)
    }

    static TABLE_DEC: [&str; Lang::COUNT] = [
        "12月", // zh_cn
        "12月", // zh_tw
        "12月", // ja_jp
        "12월", // ko_kr
        "Dez",  // de_de
        "déc.", // fr_fr
        "dic",  // es_es
        "dez",  // pt_br
        "дек",  // ru_ru
        "Ara",  // tr_tr
        "gru",  // pl_pl
        "Dec",  // en_us
    ];

    pub fn feb() -> &'static str {
        pick(&TABLE_FEB, active())
    }

    pub fn feb_in(lang: Lang) -> &'static str {
        pick(&TABLE_FEB, lang)
    }

    static TABLE_FEB: [&str; Lang::COUNT] = [
        "2月",   // zh_cn
        "2月",   // zh_tw
        "2月",   // ja_jp
        "2월",   // ko_kr
        "Feb",   // de_de
        "févr.", // fr_fr
        "feb",   // es_es
        "fev",   // pt_br
        "фев",   // ru_ru
        "Şub",   // tr_tr
        "lut",   // pl_pl
        "Feb",   // en_us
    ];

    pub fn jan() -> &'static str {
        pick(&TABLE_JAN, active())
    }

    pub fn jan_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAN, lang)
    }

    static TABLE_JAN: [&str; Lang::COUNT] = [
        "1月",   // zh_cn
        "1月",   // zh_tw
        "1月",   // ja_jp
        "1월",   // ko_kr
        "Jan",   // de_de
        "janv.", // fr_fr
        "ene",   // es_es
        "jan",   // pt_br
        "янв",   // ru_ru
        "Oca",   // tr_tr
        "sty",   // pl_pl
        "Jan",   // en_us
    ];

    pub fn java_changelog() -> &'static str {
        pick(&TABLE_JAVA_CHANGELOG, active())
    }

    pub fn java_changelog_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAVA_CHANGELOG, lang)
    }

    static TABLE_JAVA_CHANGELOG: [&str; Lang::COUNT] = [
        "Java 版更新日志",                // zh_cn
        "Java 版更新日誌",                // zh_tw
        "Java 版チェンジログ",            // ja_jp
        "Java 판 변경 로그",              // ko_kr
        "Java-Changelog",                 // de_de
        "Journal des modifications Java", // fr_fr
        "Registro de cambios de Java",    // es_es
        "Registro de alterações do Java", // pt_br
        "Журнал изменений Java",          // ru_ru
        "Java değişiklik günlüğü",        // tr_tr
        "Dziennik zmian Java",            // pl_pl
        "Java changelog",                 // en_us
    ];

    pub fn jul() -> &'static str {
        pick(&TABLE_JUL, active())
    }

    pub fn jul_in(lang: Lang) -> &'static str {
        pick(&TABLE_JUL, lang)
    }

    static TABLE_JUL: [&str; Lang::COUNT] = [
        "7月",   // zh_cn
        "7月",   // zh_tw
        "7月",   // ja_jp
        "7월",   // ko_kr
        "Jul",   // de_de
        "juil.", // fr_fr
        "jul",   // es_es
        "jul",   // pt_br
        "июл",   // ru_ru
        "Tem",   // tr_tr
        "lip",   // pl_pl
        "Jul",   // en_us
    ];

    pub fn jun() -> &'static str {
        pick(&TABLE_JUN, active())
    }

    pub fn jun_in(lang: Lang) -> &'static str {
        pick(&TABLE_JUN, lang)
    }

    static TABLE_JUN: [&str; Lang::COUNT] = [
        "6月",  // zh_cn
        "6月",  // zh_tw
        "6月",  // ja_jp
        "6월",  // ko_kr
        "Jun",  // de_de
        "juin", // fr_fr
        "jun",  // es_es
        "jun",  // pt_br
        "июн",  // ru_ru
        "Haz",  // tr_tr
        "cze",  // pl_pl
        "Jun",  // en_us
    ];

    pub fn mar() -> &'static str {
        pick(&TABLE_MAR, active())
    }

    pub fn mar_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAR, lang)
    }

    static TABLE_MAR: [&str; Lang::COUNT] = [
        "3月",  // zh_cn
        "3月",  // zh_tw
        "3月",  // ja_jp
        "3월",  // ko_kr
        "Mär",  // de_de
        "mars", // fr_fr
        "mar",  // es_es
        "mar",  // pt_br
        "мар",  // ru_ru
        "Mar",  // tr_tr
        "mar",  // pl_pl
        "Mar",  // en_us
    ];

    pub fn may() -> &'static str {
        pick(&TABLE_MAY, active())
    }

    pub fn may_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAY, lang)
    }

    static TABLE_MAY: [&str; Lang::COUNT] = [
        "5月", // zh_cn
        "5月", // zh_tw
        "5月", // ja_jp
        "5월", // ko_kr
        "Mai", // de_de
        "mai", // fr_fr
        "may", // es_es
        "mai", // pt_br
        "май", // ru_ru
        "May", // tr_tr
        "maj", // pl_pl
        "May", // en_us
    ];

    pub fn mojang_news() -> &'static str {
        pick(&TABLE_MOJANG_NEWS, active())
    }

    pub fn mojang_news_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOJANG_NEWS, lang)
    }

    static TABLE_MOJANG_NEWS: [&str; Lang::COUNT] = [
        "Mojang 新闻",        // zh_cn
        "Mojang 新聞",        // zh_tw
        "Mojang ニュース",    // ja_jp
        "Mojang 뉴스",        // ko_kr
        "Mojang-Neuigkeiten", // de_de
        "Actualités Mojang",  // fr_fr
        "Noticias de Mojang", // es_es
        "Notícias da Mojang", // pt_br
        "Новости Mojang",     // ru_ru
        "Mojang haberleri",   // tr_tr
        "Nowości Mojang",     // pl_pl
        "Mojang news",        // en_us
    ];

    pub fn month() -> &'static str {
        pick(&TABLE_MONTH, active())
    }

    pub fn month_in(lang: Lang) -> &'static str {
        pick(&TABLE_MONTH, lang)
    }

    static TABLE_MONTH: [&str; Lang::COUNT] = [
        "月份",    // zh_cn
        "月份",    // zh_tw
        "月",      // ja_jp
        "월",      // ko_kr
        "Monat",   // de_de
        "Mois",    // fr_fr
        "Mes",     // es_es
        "Mês",     // pt_br
        "Месяц",   // ru_ru
        "Ay",      // tr_tr
        "Miesiąc", // pl_pl
        "Month",   // en_us
    ];

    pub fn news() -> &'static str {
        pick(&TABLE_NEWS, active())
    }

    pub fn news_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEWS, lang)
    }

    static TABLE_NEWS: [&str; Lang::COUNT] = [
        "News", // zh_cn
        "News", // zh_tw
        "News", // ja_jp
        "News", // ko_kr
        "News", // de_de
        "News", // fr_fr
        "News", // es_es
        "News", // pt_br
        "News", // ru_ru
        "News", // tr_tr
        "News", // pl_pl
        "News", // en_us
    ];

    pub fn nov() -> &'static str {
        pick(&TABLE_NOV, active())
    }

    pub fn nov_in(lang: Lang) -> &'static str {
        pick(&TABLE_NOV, lang)
    }

    static TABLE_NOV: [&str; Lang::COUNT] = [
        "11月", // zh_cn
        "11月", // zh_tw
        "11月", // ja_jp
        "11월", // ko_kr
        "Nov",  // de_de
        "nov.", // fr_fr
        "nov",  // es_es
        "nov",  // pt_br
        "ноя",  // ru_ru
        "Kas",  // tr_tr
        "lis",  // pl_pl
        "Nov",  // en_us
    ];

    pub fn oct() -> &'static str {
        pick(&TABLE_OCT, active())
    }

    pub fn oct_in(lang: Lang) -> &'static str {
        pick(&TABLE_OCT, lang)
    }

    static TABLE_OCT: [&str; Lang::COUNT] = [
        "10月", // zh_cn
        "10月", // zh_tw
        "10月", // ja_jp
        "10월", // ko_kr
        "Okt",  // de_de
        "oct.", // fr_fr
        "oct",  // es_es
        "out",  // pt_br
        "окт",  // ru_ru
        "Eki",  // tr_tr
        "paź",  // pl_pl
        "Oct",  // en_us
    ];

    pub fn release() -> &'static str {
        pick(&TABLE_RELEASE, active())
    }

    pub fn release_in(lang: Lang) -> &'static str {
        pick(&TABLE_RELEASE, lang)
    }

    static TABLE_RELEASE: [&str; Lang::COUNT] = [
        "正式版",          // zh_cn
        "正式版",          // zh_tw
        "リリース",        // ja_jp
        "정식 버전",       // ko_kr
        "Release",         // de_de
        "Version stable",  // fr_fr
        "Versión estable", // es_es
        "Versão estável",  // pt_br
        "Релиз",           // ru_ru
        "Sürüm",           // tr_tr
        "Wydanie",         // pl_pl
        "Release",         // en_us
    ];

    pub fn search_news() -> &'static str {
        pick(&TABLE_SEARCH_NEWS, active())
    }

    pub fn search_news_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_NEWS, lang)
    }

    static TABLE_SEARCH_NEWS: [&str; Lang::COUNT] = [
        "搜索新闻...",                  // zh_cn
        "搜尋新聞...",                  // zh_tw
        "ニュースを検索...",            // ja_jp
        "뉴스 검색...",                 // ko_kr
        "Neuigkeiten durchsuchen...",   // de_de
        "Rechercher des actualités...", // fr_fr
        "Buscar noticias...",           // es_es
        "Pesquisar notícias...",        // pt_br
        "Поиск новостей...",            // ru_ru
        "Haberlerde ara...",            // tr_tr
        "Szukaj nowości...",            // pl_pl
        "Search news...",               // en_us
    ];

    pub fn sep() -> &'static str {
        pick(&TABLE_SEP, active())
    }

    pub fn sep_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEP, lang)
    }

    static TABLE_SEP: [&str; Lang::COUNT] = [
        "9月",   // zh_cn
        "9月",   // zh_tw
        "9月",   // ja_jp
        "9월",   // ko_kr
        "Sep",   // de_de
        "sept.", // fr_fr
        "sep",   // es_es
        "set",   // pt_br
        "сен",   // ru_ru
        "Eyl",   // tr_tr
        "wrz",   // pl_pl
        "Sep",   // en_us
    ];

    pub fn snapshot() -> &'static str {
        pick(&TABLE_SNAPSHOT, active())
    }

    pub fn snapshot_in(lang: Lang) -> &'static str {
        pick(&TABLE_SNAPSHOT, lang)
    }

    static TABLE_SNAPSHOT: [&str; Lang::COUNT] = [
        "快照",             // zh_cn
        "快照",             // zh_tw
        "スナップショット", // ja_jp
        "스냅샷",           // ko_kr
        "Snapshot",         // de_de
        "Snapshot",         // fr_fr
        "Snapshot",         // es_es
        "Snapshot",         // pt_br
        "Снимок",           // ru_ru
        "Snapshot",         // tr_tr
        "Snapshot",         // pl_pl
        "Snapshot",         // en_us
    ];

    pub fn type_label() -> &'static str {
        pick(&TABLE_TYPE_LABEL, active())
    }

    pub fn type_label_in(lang: Lang) -> &'static str {
        pick(&TABLE_TYPE_LABEL, lang)
    }

    static TABLE_TYPE_LABEL: [&str; Lang::COUNT] = [
        "类型", // zh_cn
        "類型", // zh_tw
        "種類", // ja_jp
        "종류", // ko_kr
        "Typ",  // de_de
        "Type", // fr_fr
        "Tipo", // es_es
        "Tipo", // pt_br
        "Тип",  // ru_ru
        "Tür",  // tr_tr
        "Typ",  // pl_pl
        "Type", // en_us
    ];

    pub fn year() -> &'static str {
        pick(&TABLE_YEAR, active())
    }

    pub fn year_in(lang: Lang) -> &'static str {
        pick(&TABLE_YEAR, lang)
    }

    static TABLE_YEAR: [&str; Lang::COUNT] = [
        "年份",  // zh_cn
        "年份",  // zh_tw
        "年",    // ja_jp
        "연도",  // ko_kr
        "Jahr",  // de_de
        "Année", // fr_fr
        "Año",   // es_es
        "Ano",   // pt_br
        "Год",   // ru_ru
        "Yıl",   // tr_tr
        "Rok",   // pl_pl
        "Year",  // en_us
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
/// NewsSearchPanel strings.
pub mod news_search_panel {
    use super::super::{Lang, active, pick};

    pub fn search_news() -> &'static str {
        pick(&TABLE_SEARCH_NEWS, active())
    }

    pub fn search_news_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_NEWS, lang)
    }

    static TABLE_SEARCH_NEWS: [&str; Lang::COUNT] = [
        "搜索新闻...",                  // zh_cn
        "搜尋新聞...",                  // zh_tw
        "ニュースを検索...",            // ja_jp
        "뉴스 검색...",                 // ko_kr
        "Neuigkeiten durchsuchen...",   // de_de
        "Rechercher des actualités...", // fr_fr
        "Buscar noticias...",           // es_es
        "Pesquisar notícias...",        // pt_br
        "Поиск новостей...",            // ru_ru
        "Haberlerde ara...",            // tr_tr
        "Szukaj nowości...",            // pl_pl
        "Search news...",               // en_us
    ];

    pub fn type_label() -> &'static str {
        pick(&TABLE_TYPE_LABEL, active())
    }

    pub fn type_label_in(lang: Lang) -> &'static str {
        pick(&TABLE_TYPE_LABEL, lang)
    }

    static TABLE_TYPE_LABEL: [&str; Lang::COUNT] = [
        "类型", // zh_cn
        "類型", // zh_tw
        "種類", // ja_jp
        "종류", // ko_kr
        "Typ",  // de_de
        "Type", // fr_fr
        "Tipo", // es_es
        "Tipo", // pt_br
        "Тип",  // ru_ru
        "Tür",  // tr_tr
        "Typ",  // pl_pl
        "Type", // en_us
    ];

    pub fn year() -> &'static str {
        pick(&TABLE_YEAR, active())
    }

    pub fn year_in(lang: Lang) -> &'static str {
        pick(&TABLE_YEAR, lang)
    }

    static TABLE_YEAR: [&str; Lang::COUNT] = [
        "年份",  // zh_cn
        "年份",  // zh_tw
        "年",    // ja_jp
        "연도",  // ko_kr
        "Jahr",  // de_de
        "Année", // fr_fr
        "Año",   // es_es
        "Ano",   // pt_br
        "Год",   // ru_ru
        "Yıl",   // tr_tr
        "Rok",   // pl_pl
        "Year",  // en_us
    ];
    pub fn month() -> &'static str {
        pick(&TABLE_MONTH, active())
    }

    pub fn month_in(lang: Lang) -> &'static str {
        pick(&TABLE_MONTH, lang)
    }

    static TABLE_MONTH: [&str; Lang::COUNT] = [
        "月份",    // zh_cn
        "月份",    // zh_tw
        "月",      // ja_jp
        "월",      // ko_kr
        "Monat",   // de_de
        "Mois",    // fr_fr
        "Mes",     // es_es
        "Mês",     // pt_br
        "Месяц",   // ru_ru
        "Ay",      // tr_tr
        "Miesiąc", // pl_pl
        "Month",   // en_us
    ];

    pub fn all() -> &'static str {
        pick(&TABLE_ALL, active())
    }

    pub fn all_in(lang: Lang) -> &'static str {
        pick(&TABLE_ALL, lang)
    }

    static TABLE_ALL: [&str; Lang::COUNT] = [
        "全部",      // zh_cn
        "全部",      // zh_tw
        "すべて",    // ja_jp
        "전체",      // ko_kr
        "Alle",      // de_de
        "Tous",      // fr_fr
        "Todos",     // es_es
        "Todos",     // pt_br
        "Все",       // ru_ru
        "Tümü",      // tr_tr
        "Wszystkie", // pl_pl
        "All",       // en_us
    ];

    pub fn java_changelog() -> &'static str {
        pick(&TABLE_JAVA_CHANGELOG, active())
    }

    pub fn java_changelog_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAVA_CHANGELOG, lang)
    }

    static TABLE_JAVA_CHANGELOG: [&str; Lang::COUNT] = [
        "Java 版更新日志",                // zh_cn
        "Java 版更新日誌",                // zh_tw
        "Java 版チェンジログ",            // ja_jp
        "Java 판 변경 로그",              // ko_kr
        "Java-Changelog",                 // de_de
        "Journal des modifications Java", // fr_fr
        "Registro de cambios de Java",    // es_es
        "Registro de alterações do Java", // pt_br
        "Журнал изменений Java",          // ru_ru
        "Java değişiklik günlüğü",        // tr_tr
        "Dziennik zmian Java",            // pl_pl
        "Java changelog",                 // en_us
    ];

    pub fn mojang_news() -> &'static str {
        pick(&TABLE_MOJANG_NEWS, active())
    }

    pub fn mojang_news_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOJANG_NEWS, lang)
    }

    static TABLE_MOJANG_NEWS: [&str; Lang::COUNT] = [
        "Mojang 新闻",        // zh_cn
        "Mojang 新聞",        // zh_tw
        "Mojang ニュース",    // ja_jp
        "Mojang 뉴스",        // ko_kr
        "Mojang-Neuigkeiten", // de_de
        "Actualités Mojang",  // fr_fr
        "Noticias de Mojang", // es_es
        "Notícias da Mojang", // pt_br
        "Новости Mojang",     // ru_ru
        "Mojang haberleri",   // tr_tr
        "Nowości Mojang",     // pl_pl
        "Mojang news",        // en_us
    ];

    pub fn jan() -> &'static str {
        pick(&TABLE_JAN, active())
    }

    pub fn jan_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAN, lang)
    }

    static TABLE_JAN: [&str; Lang::COUNT] = [
        "1月",   // zh_cn
        "1月",   // zh_tw
        "1月",   // ja_jp
        "1월",   // ko_kr
        "Jan",   // de_de
        "janv.", // fr_fr
        "ene",   // es_es
        "jan",   // pt_br
        "янв",   // ru_ru
        "Oca",   // tr_tr
        "sty",   // pl_pl
        "Jan",   // en_us
    ];

    pub fn feb() -> &'static str {
        pick(&TABLE_FEB, active())
    }

    pub fn feb_in(lang: Lang) -> &'static str {
        pick(&TABLE_FEB, lang)
    }

    static TABLE_FEB: [&str; Lang::COUNT] = [
        "2月",   // zh_cn
        "2月",   // zh_tw
        "2月",   // ja_jp
        "2월",   // ko_kr
        "Feb",   // de_de
        "févr.", // fr_fr
        "feb",   // es_es
        "fev",   // pt_br
        "фев",   // ru_ru
        "Şub",   // tr_tr
        "lut",   // pl_pl
        "Feb",   // en_us
    ];

    pub fn mar() -> &'static str {
        pick(&TABLE_MAR, active())
    }

    pub fn mar_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAR, lang)
    }

    static TABLE_MAR: [&str; Lang::COUNT] = [
        "3月",  // zh_cn
        "3月",  // zh_tw
        "3月",  // ja_jp
        "3월",  // ko_kr
        "Mär",  // de_de
        "mars", // fr_fr
        "mar",  // es_es
        "mar",  // pt_br
        "мар",  // ru_ru
        "Mar",  // tr_tr
        "mar",  // pl_pl
        "Mar",  // en_us
    ];

    pub fn apr() -> &'static str {
        pick(&TABLE_APR, active())
    }

    pub fn apr_in(lang: Lang) -> &'static str {
        pick(&TABLE_APR, lang)
    }

    static TABLE_APR: [&str; Lang::COUNT] = [
        "4月",  // zh_cn
        "4月",  // zh_tw
        "4月",  // ja_jp
        "4월",  // ko_kr
        "Apr",  // de_de
        "avr.", // fr_fr
        "abr",  // es_es
        "abr",  // pt_br
        "апр",  // ru_ru
        "Nis",  // tr_tr
        "kwi",  // pl_pl
        "Apr",  // en_us
    ];

    pub fn may() -> &'static str {
        pick(&TABLE_MAY, active())
    }

    pub fn may_in(lang: Lang) -> &'static str {
        pick(&TABLE_MAY, lang)
    }

    static TABLE_MAY: [&str; Lang::COUNT] = [
        "5月", // zh_cn
        "5月", // zh_tw
        "5月", // ja_jp
        "5월", // ko_kr
        "Mai", // de_de
        "mai", // fr_fr
        "may", // es_es
        "mai", // pt_br
        "май", // ru_ru
        "May", // tr_tr
        "maj", // pl_pl
        "May", // en_us
    ];

    pub fn jun() -> &'static str {
        pick(&TABLE_JUN, active())
    }

    pub fn jun_in(lang: Lang) -> &'static str {
        pick(&TABLE_JUN, lang)
    }

    static TABLE_JUN: [&str; Lang::COUNT] = [
        "6月",  // zh_cn
        "6月",  // zh_tw
        "6月",  // ja_jp
        "6월",  // ko_kr
        "Jun",  // de_de
        "juin", // fr_fr
        "jun",  // es_es
        "jun",  // pt_br
        "июн",  // ru_ru
        "Haz",  // tr_tr
        "cze",  // pl_pl
        "Jun",  // en_us
    ];

    pub fn jul() -> &'static str {
        pick(&TABLE_JUL, active())
    }

    pub fn jul_in(lang: Lang) -> &'static str {
        pick(&TABLE_JUL, lang)
    }

    static TABLE_JUL: [&str; Lang::COUNT] = [
        "7月",   // zh_cn
        "7月",   // zh_tw
        "7月",   // ja_jp
        "7월",   // ko_kr
        "Jul",   // de_de
        "juil.", // fr_fr
        "jul",   // es_es
        "jul",   // pt_br
        "июл",   // ru_ru
        "Tem",   // tr_tr
        "lip",   // pl_pl
        "Jul",   // en_us
    ];

    pub fn aug() -> &'static str {
        pick(&TABLE_AUG, active())
    }

    pub fn aug_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUG, lang)
    }

    static TABLE_AUG: [&str; Lang::COUNT] = [
        "8月",  // zh_cn
        "8月",  // zh_tw
        "8月",  // ja_jp
        "8월",  // ko_kr
        "Aug",  // de_de
        "août", // fr_fr
        "ago",  // es_es
        "ago",  // pt_br
        "авг",  // ru_ru
        "Ağu",  // tr_tr
        "sie",  // pl_pl
        "Aug",  // en_us
    ];

    pub fn sep() -> &'static str {
        pick(&TABLE_SEP, active())
    }

    pub fn sep_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEP, lang)
    }

    static TABLE_SEP: [&str; Lang::COUNT] = [
        "9月",   // zh_cn
        "9月",   // zh_tw
        "9月",   // ja_jp
        "9월",   // ko_kr
        "Sep",   // de_de
        "sept.", // fr_fr
        "sep",   // es_es
        "set",   // pt_br
        "сен",   // ru_ru
        "Eyl",   // tr_tr
        "wrz",   // pl_pl
        "Sep",   // en_us
    ];

    pub fn oct() -> &'static str {
        pick(&TABLE_OCT, active())
    }

    pub fn oct_in(lang: Lang) -> &'static str {
        pick(&TABLE_OCT, lang)
    }

    static TABLE_OCT: [&str; Lang::COUNT] = [
        "10月", // zh_cn
        "10月", // zh_tw
        "10月", // ja_jp
        "10월", // ko_kr
        "Okt",  // de_de
        "oct.", // fr_fr
        "oct",  // es_es
        "out",  // pt_br
        "окт",  // ru_ru
        "Eki",  // tr_tr
        "paź",  // pl_pl
        "Oct",  // en_us
    ];

    pub fn nov() -> &'static str {
        pick(&TABLE_NOV, active())
    }

    pub fn nov_in(lang: Lang) -> &'static str {
        pick(&TABLE_NOV, lang)
    }

    static TABLE_NOV: [&str; Lang::COUNT] = [
        "11月", // zh_cn
        "11月", // zh_tw
        "11月", // ja_jp
        "11월", // ko_kr
        "Nov",  // de_de
        "nov.", // fr_fr
        "nov",  // es_es
        "nov",  // pt_br
        "ноя",  // ru_ru
        "Kas",  // tr_tr
        "lis",  // pl_pl
        "Nov",  // en_us
    ];

    pub fn dec() -> &'static str {
        pick(&TABLE_DEC, active())
    }

    pub fn dec_in(lang: Lang) -> &'static str {
        pick(&TABLE_DEC, lang)
    }

    static TABLE_DEC: [&str; Lang::COUNT] = [
        "12月", // zh_cn
        "12月", // zh_tw
        "12月", // ja_jp
        "12월", // ko_kr
        "Dez",  // de_de
        "déc.", // fr_fr
        "dic",  // es_es
        "dez",  // pt_br
        "дек",  // ru_ru
        "Ara",  // tr_tr
        "gru",  // pl_pl
        "Dec",  // en_us
    ];
}

/// NewsCard strings.
pub mod news_card {
    use super::super::{Lang, active, pick};

    pub fn release() -> &'static str {
        pick(&TABLE_RELEASE, active())
    }

    pub fn release_in(lang: Lang) -> &'static str {
        pick(&TABLE_RELEASE, lang)
    }

    static TABLE_RELEASE: [&str; Lang::COUNT] = [
        "正式版",          // zh_cn
        "正式版",          // zh_tw
        "リリース",        // ja_jp
        "정식 버전",       // ko_kr
        "Release",         // de_de
        "Version stable",  // fr_fr
        "Versión estable", // es_es
        "Versão estável",  // pt_br
        "Релиз",           // ru_ru
        "Sürüm",           // tr_tr
        "Wydanie",         // pl_pl
        "Release",         // en_us
    ];

    pub fn snapshot() -> &'static str {
        pick(&TABLE_SNAPSHOT, active())
    }

    pub fn snapshot_in(lang: Lang) -> &'static str {
        pick(&TABLE_SNAPSHOT, lang)
    }

    static TABLE_SNAPSHOT: [&str; Lang::COUNT] = [
        "快照",             // zh_cn
        "快照",             // zh_tw
        "スナップショット", // ja_jp
        "스냅샷",           // ko_kr
        "Snapshot",         // de_de
        "Snapshot",         // fr_fr
        "Snapshot",         // es_es
        "Snapshot",         // pt_br
        "Снимок",           // ru_ru
        "Snapshot",         // tr_tr
        "Snapshot",         // pl_pl
        "Snapshot",         // en_us
    ];
}

/// NewsDetail strings.
pub mod news_detail {
    use super::super::{Lang, active, pick};

    pub fn release() -> &'static str {
        pick(&TABLE_RELEASE, active())
    }

    pub fn release_in(lang: Lang) -> &'static str {
        pick(&TABLE_RELEASE, lang)
    }

    static TABLE_RELEASE: [&str; Lang::COUNT] = [
        "正式版",          // zh_cn
        "正式版",          // zh_tw
        "リリース",        // ja_jp
        "정식 버전",       // ko_kr
        "Release",         // de_de
        "Version stable",  // fr_fr
        "Versión estable", // es_es
        "Versão estável",  // pt_br
        "Релиз",           // ru_ru
        "Sürüm",           // tr_tr
        "Wydanie",         // pl_pl
        "Release",         // en_us
    ];

    pub fn snapshot() -> &'static str {
        pick(&TABLE_SNAPSHOT, active())
    }

    pub fn snapshot_in(lang: Lang) -> &'static str {
        pick(&TABLE_SNAPSHOT, lang)
    }

    static TABLE_SNAPSHOT: [&str; Lang::COUNT] = [
        "快照",             // zh_cn
        "快照",             // zh_tw
        "スナップショット", // ja_jp
        "스냅샷",           // ko_kr
        "Snapshot",         // de_de
        "Snapshot",         // fr_fr
        "Snapshot",         // es_es
        "Snapshot",         // pt_br
        "Снимок",           // ru_ru
        "Snapshot",         // tr_tr
        "Snapshot",         // pl_pl
        "Snapshot",         // en_us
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
