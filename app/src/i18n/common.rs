// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Strings shared by more than one area: the empty state and the dropdown overlay

/// DropdownOverlay strings.
pub mod dropdown_overlay {
    use super::super::{Lang, active, pick};

    pub fn add_account() -> &'static str {
        pick(&TABLE_ADD_ACCOUNT, active())
    }

    pub fn add_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADD_ACCOUNT, lang)
    }

    static TABLE_ADD_ACCOUNT: [&str; Lang::COUNT] = [
        "添加账户",          // zh_cn
        "新增帳戶",          // zh_tw
        "アカウントを追加",  // ja_jp
        "계정 추가",         // ko_kr
        "Konto hinzufügen",  // de_de
        "Ajouter un compte", // fr_fr
        "Añadir cuenta",     // es_es
        "Adicionar conta",   // pt_br
        "Добавить аккаунт",  // ru_ru
        "Hesap ekle",        // tr_tr
        "Dodaj konto",       // pl_pl
        "Add account",       // en_us
    ];
}

/// EmptyState strings.
pub mod empty_state {
    use super::super::{Lang, active, pick};

    pub fn click_here_to_retry() -> &'static str {
        pick(&TABLE_CLICK_HERE_TO_RETRY, active())
    }

    pub fn click_here_to_retry_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLICK_HERE_TO_RETRY, lang)
    }

    static TABLE_CLICK_HERE_TO_RETRY: [&str; Lang::COUNT] = [
        "点击此处重试",                            // zh_cn
        "點擊此處重試",                            // zh_tw
        "ここをクリックして再試行",                // ja_jp
        "여기를 클릭하여 다시 시도",               // ko_kr
        "Hier klicken, um es erneut zu versuchen", // de_de
        "Cliquez ici pour réessayer",              // fr_fr
        "Haz clic aquí para reintentar",           // es_es
        "Clique aqui para tentar novamente",       // pt_br
        "Нажмите здесь, чтобы повторить",          // ru_ru
        "Yeniden denemek için buraya tıklayın",    // tr_tr
        "Kliknij tutaj, aby spróbować ponownie",   // pl_pl
        "Click here to retry",                     // en_us
    ];

    pub fn no_results_match_the_current_filter() -> &'static str {
        pick(&TABLE_NO_RESULTS_MATCH_THE_CURRENT_FILTER, active())
    }

    pub fn no_results_match_the_current_filter_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_RESULTS_MATCH_THE_CURRENT_FILTER, lang)
    }

    static TABLE_NO_RESULTS_MATCH_THE_CURRENT_FILTER: [&str; Lang::COUNT] = [
        "此视图筛选条件无匹配结果",                          // zh_cn
        "目前篩選條件沒有符合的結果",                        // zh_tw
        "現在のフィルターに一致する結果はありません",        // ja_jp
        "현재 필터와 일치하는 결과가 없습니다",              // ko_kr
        "Keine Ergebnisse entsprechen dem aktuellen Filter", // de_de
        "Aucun résultat ne correspond au filtre actuel",     // fr_fr
        "Ningún resultado coincide con el filtro actual",    // es_es
        "Nenhum resultado corresponde ao filtro atual",      // pt_br
        "Нет результатов, соответствующих текущему фильтру", // ru_ru
        "Geçerli filtreyle eşleşen sonuç yok",               // tr_tr
        "Brak wyników pasujących do bieżącego filtru",       // pl_pl
        "No results match the current filter",               // en_us
    ];

    pub fn search_failed_please_try_again() -> &'static str {
        pick(&TABLE_SEARCH_FAILED_PLEASE_TRY_AGAIN, active())
    }

    pub fn search_failed_please_try_again_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_FAILED_PLEASE_TRY_AGAIN, lang)
    }

    static TABLE_SEARCH_FAILED_PLEASE_TRY_AGAIN: [&str; Lang::COUNT] = [
        "搜索失败，请检查网络连接",                        // zh_cn
        "搜尋失敗，請檢查網路連線",                        // zh_tw
        "検索に失敗しました。もう一度お試しください",      // ja_jp
        "검색에 실패했습니다. 다시 시도해 주세요",         // ko_kr
        "Suche fehlgeschlagen, bitte erneut versuchen",    // de_de
        "Échec de la recherche, veuillez réessayer",       // fr_fr
        "La búsqueda ha fallado, inténtalo de nuevo",      // es_es
        "A pesquisa falhou, tente novamente",              // pt_br
        "Поиск не удался, попробуйте ещё раз",             // ru_ru
        "Arama başarısız oldu, lütfen tekrar deneyin",     // tr_tr
        "Wyszukiwanie nie powiodło się, spróbuj ponownie", // pl_pl
        "Search failed, please try again",                 // en_us
    ];
}
