// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The command palette

/// CommandText strings.
pub mod command_text {
    use super::super::{Lang, active, pick};

    pub fn add_game_profile() -> &'static str {
        pick(&TABLE_ADD_GAME_PROFILE, active())
    }

    pub fn add_game_profile_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADD_GAME_PROFILE, lang)
    }

    static TABLE_ADD_GAME_PROFILE: [&str; Lang::COUNT] = [
        "添加游戏档案",             // zh_cn
        "新增遊戲設定檔",           // zh_tw
        "ゲームプロファイルを追加", // ja_jp
        "게임 프로필 추가",         // ko_kr
        "Spielprofil hinzufügen",   // de_de
        "Ajouter un profil de jeu", // fr_fr
        "Añadir perfil de juego",   // es_es
        "Adicionar perfil de jogo", // pt_br
        "Добавить игровой профиль", // ru_ru
        "Oyun profili ekle",        // tr_tr
        "Dodaj profil gry",         // pl_pl
        "Add game profile",         // en_us
    ];

    pub fn back() -> &'static str {
        pick(&TABLE_BACK, active())
    }

    pub fn back_in(lang: Lang) -> &'static str {
        pick(&TABLE_BACK, lang)
    }

    static TABLE_BACK: [&str; Lang::COUNT] = [
        "返回",   // zh_cn
        "返回",   // zh_tw
        "戻る",   // ja_jp
        "뒤로",   // ko_kr
        "Zurück", // de_de
        "Retour", // fr_fr
        "Volver", // es_es
        "Voltar", // pt_br
        "Назад",  // ru_ru
        "Geri",   // tr_tr
        "Wstecz", // pl_pl
        "Back",   // en_us
    ];

    pub fn close() -> &'static str {
        pick(&TABLE_CLOSE, active())
    }

    pub fn close_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLOSE, lang)
    }

    static TABLE_CLOSE: [&str; Lang::COUNT] = [
        "关闭",      // zh_cn
        "關閉",      // zh_tw
        "閉じる",    // ja_jp
        "닫기",      // ko_kr
        "Schließen", // de_de
        "Fermer",    // fr_fr
        "Cerrar",    // es_es
        "Fechar",    // pt_br
        "Закрыть",   // ru_ru
        "Kapat",     // tr_tr
        "Zamknij",   // pl_pl
        "Close",     // en_us
    ];

    pub fn commands() -> &'static str {
        pick(&TABLE_COMMANDS, active())
    }

    pub fn commands_in(lang: Lang) -> &'static str {
        pick(&TABLE_COMMANDS, lang)
    }

    static TABLE_COMMANDS: [&str; Lang::COUNT] = [
        "命令",      // zh_cn
        "命令",      // zh_tw
        "コマンド",  // ja_jp
        "명령",      // ko_kr
        "Befehle",   // de_de
        "Commandes", // fr_fr
        "Comandos",  // es_es
        "Comandos",  // pt_br
        "Команды",   // ru_ru
        "Komutlar",  // tr_tr
        "Polecenia", // pl_pl
        "Commands",  // en_us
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

    pub fn instances() -> &'static str {
        pick(&TABLE_INSTANCES, active())
    }

    pub fn instances_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTANCES, lang)
    }

    static TABLE_INSTANCES: [&str; Lang::COUNT] = [
        "实例",         // zh_cn
        "實例",         // zh_tw
        "インスタンス", // ja_jp
        "인스턴스",     // ko_kr
        "Instanzen",    // de_de
        "Instances",    // fr_fr
        "Instancias",   // es_es
        "Instâncias",   // pt_br
        "Экземпляры",   // ru_ru
        "Örnekler",     // tr_tr
        "Instancje",    // pl_pl
        "Instances",    // en_us
    ];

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

    pub fn launch_instance() -> &'static str {
        pick(&TABLE_LAUNCH_INSTANCE, active())
    }

    pub fn launch_instance_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAUNCH_INSTANCE, lang)
    }

    static TABLE_LAUNCH_INSTANCE: [&str; Lang::COUNT] = [
        "启动实例",            // zh_cn
        "啟動實例",            // zh_tw
        "インスタンスを起動",  // ja_jp
        "인스턴스 실행",       // ko_kr
        "Instanz starten",     // de_de
        "Lancer l'instance",   // fr_fr
        "Iniciar instancia",   // es_es
        "Iniciar instância",   // pt_br
        "Запустить экземпляр", // ru_ru
        "Örneği başlat",       // tr_tr
        "Uruchom instancję",   // pl_pl
        "Launch instance",     // en_us
    ];

    pub fn mod_item() -> &'static str {
        pick(&TABLE_MOD_ITEM, active())
    }

    pub fn mod_item_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEM, lang)
    }

    static TABLE_MOD_ITEM: [&str; Lang::COUNT] = [
        "模组", // zh_cn
        "模組", // zh_tw
        "Mod",  // ja_jp
        "모드", // ko_kr
        "Mod",  // de_de
        "Mod",  // fr_fr
        "Mod",  // es_es
        "Mod",  // pt_br
        "Мод",  // ru_ru
        "Mod",  // tr_tr
        "Mod",  // pl_pl
        "Mod",  // en_us
    ];

    pub fn modpack() -> &'static str {
        pick(&TABLE_MODPACK, active())
    }

    pub fn modpack_in(lang: Lang) -> &'static str {
        pick(&TABLE_MODPACK, lang)
    }

    static TABLE_MODPACK: [&str; Lang::COUNT] = [
        "整合包",     // zh_cn
        "整合包",     // zh_tw
        "Modpack",    // ja_jp
        "모드팩",     // ko_kr
        "Modpack",    // de_de
        "Modpack",    // fr_fr
        "Modpack",    // es_es
        "Modpack",    // pt_br
        "Модпак",     // ru_ru
        "Mod paketi", // tr_tr
        "Modpack",    // pl_pl
        "Modpack",    // en_us
    ];

    pub fn no_matching_results() -> &'static str {
        pick(&TABLE_NO_MATCHING_RESULTS, active())
    }

    pub fn no_matching_results_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_MATCHING_RESULTS, lang)
    }

    static TABLE_NO_MATCHING_RESULTS: [&str; Lang::COUNT] = [
        "没有匹配的结果",                  // zh_cn
        "沒有匹配的結果",                  // zh_tw
        "一致する結果がありません",        // ja_jp
        "일치하는 결과가 없습니다",        // ko_kr
        "Keine passenden Ergebnisse",      // de_de
        "Aucun résultat correspondant",    // fr_fr
        "No hay resultados coincidentes",  // es_es
        "Nenhum resultado correspondente", // pt_br
        "Нет подходящих результатов",      // ru_ru
        "Eşleşen sonuç yok",               // tr_tr
        "Brak pasujących wyników",         // pl_pl
        "No matching results",             // en_us
    ];

    pub fn open() -> &'static str {
        pick(&TABLE_OPEN, active())
    }

    pub fn open_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN, lang)
    }

    static TABLE_OPEN: [&str; Lang::COUNT] = [
        "打开",    // zh_cn
        "開啟",    // zh_tw
        "開く",    // ja_jp
        "열기",    // ko_kr
        "Öffnen",  // de_de
        "Ouvrir",  // fr_fr
        "Abrir",   // es_es
        "Abrir",   // pt_br
        "Открыть", // ru_ru
        "Aç",      // tr_tr
        "Otwórz",  // pl_pl
        "Open",    // en_us
    ];

    pub fn open_mods_list() -> &'static str {
        pick(&TABLE_OPEN_MODS_LIST, active())
    }

    pub fn open_mods_list_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_MODS_LIST, lang)
    }

    static TABLE_OPEN_MODS_LIST: [&str; Lang::COUNT] = [
        "打开模组列表",             // zh_cn
        "開啟模組列表",             // zh_tw
        "Mod一覧を開く",            // ja_jp
        "모드 목록 열기",           // ko_kr
        "Mod-Liste öffnen",         // de_de
        "Ouvrir la liste des mods", // fr_fr
        "Abrir lista de mods",      // es_es
        "Abrir lista de mods",      // pt_br
        "Открыть список модов",     // ru_ru
        "Mod listesini aç",         // tr_tr
        "Otwórz listę modów",       // pl_pl
        "Open mods list",           // en_us
    ];

    pub fn open_resource_packs_list() -> &'static str {
        pick(&TABLE_OPEN_RESOURCE_PACKS_LIST, active())
    }

    pub fn open_resource_packs_list_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_RESOURCE_PACKS_LIST, lang)
    }

    static TABLE_OPEN_RESOURCE_PACKS_LIST: [&str; Lang::COUNT] = [
        "打开资源包列表",                          // zh_cn
        "開啟資源包列表",                          // zh_tw
        "リソースパック一覧を開く",                // ja_jp
        "리소스 팩 목록 열기",                     // ko_kr
        "Ressourcenpaketliste öffnen",             // de_de
        "Ouvrir la liste des packs de ressources", // fr_fr
        "Abrir lista de paquetes de recursos",     // es_es
        "Abrir lista de pacotes de recursos",      // pt_br
        "Открыть список ресурспаков",              // ru_ru
        "Kaynak paketleri listesini aç",           // tr_tr
        "Otwórz listę paczek zasobów",             // pl_pl
        "Open resource packs list",                // en_us
    ];

    pub fn open_saves_list() -> &'static str {
        pick(&TABLE_OPEN_SAVES_LIST, active())
    }

    pub fn open_saves_list_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_SAVES_LIST, lang)
    }

    static TABLE_OPEN_SAVES_LIST: [&str; Lang::COUNT] = [
        "打开存档列表",                      // zh_cn
        "開啟存檔列表",                      // zh_tw
        "ワールド一覧を開く",                // ja_jp
        "월드 목록 열기",                    // ko_kr
        "Weltenliste öffnen",                // de_de
        "Ouvrir la liste des sauvegardes",   // fr_fr
        "Abrir lista de partidas guardadas", // es_es
        "Abrir lista de mundos",             // pt_br
        "Открыть список сохранений",         // ru_ru
        "Kayıt listesini aç",                // tr_tr
        "Otwórz listę światów",              // pl_pl
        "Open saves list",                   // en_us
    ];

    pub fn open_settings() -> &'static str {
        pick(&TABLE_OPEN_SETTINGS, active())
    }

    pub fn open_settings_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_SETTINGS, lang)
    }

    static TABLE_OPEN_SETTINGS: [&str; Lang::COUNT] = [
        "打开设置",              // zh_cn
        "開啟設定",              // zh_tw
        "設定を開く",            // ja_jp
        "설정 열기",             // ko_kr
        "Einstellungen öffnen",  // de_de
        "Ouvrir les paramètres", // fr_fr
        "Abrir ajustes",         // es_es
        "Abrir configurações",   // pt_br
        "Открыть настройки",     // ru_ru
        "Ayarları aç",           // tr_tr
        "Otwórz ustawienia",     // pl_pl
        "Open settings",         // en_us
    ];

    pub fn resource_pack() -> &'static str {
        pick(&TABLE_RESOURCE_PACK, active())
    }

    pub fn resource_pack_in(lang: Lang) -> &'static str {
        pick(&TABLE_RESOURCE_PACK, lang)
    }

    static TABLE_RESOURCE_PACK: [&str; Lang::COUNT] = [
        "资源包",              // zh_cn
        "資源包",              // zh_tw
        "リソースパック",      // ja_jp
        "리소스 팩",           // ko_kr
        "Ressourcenpaket",     // de_de
        "Pack de ressources",  // fr_fr
        "Paquete de recursos", // es_es
        "Pacote de recursos",  // pt_br
        "Ресурспак",           // ru_ru
        "Kaynak paketi",       // tr_tr
        "Pakiet zasobów",      // pl_pl
        "Resource Pack",       // en_us
    ];

    pub fn search_actions() -> &'static str {
        pick(&TABLE_SEARCH_ACTIONS, active())
    }

    pub fn search_actions_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_ACTIONS, lang)
    }

    static TABLE_SEARCH_ACTIONS: [&str; Lang::COUNT] = [
        "搜索操作…",               // zh_cn
        "搜尋操作…",               // zh_tw
        "操作を検索…",             // ja_jp
        "작업 검색…",              // ko_kr
        "Aktionen durchsuchen…",   // de_de
        "Rechercher des actions…", // fr_fr
        "Buscar acciones…",        // es_es
        "Pesquisar ações…",        // pt_br
        "Поиск действий…",         // ru_ru
        "İşlemlerde ara…",         // tr_tr
        "Szukaj działań…",         // pl_pl
        "Search actions…",         // en_us
    ];

    pub fn search_commands_or_instances() -> &'static str {
        pick(&TABLE_SEARCH_COMMANDS_OR_INSTANCES, active())
    }

    pub fn search_commands_or_instances_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_COMMANDS_OR_INSTANCES, lang)
    }

    static TABLE_SEARCH_COMMANDS_OR_INSTANCES: [&str; Lang::COUNT] = [
        "搜索命令或实例…",                            // zh_cn
        "搜尋命令或實例…",                            // zh_tw
        "コマンドまたはインスタンスを検索…",          // ja_jp
        "명령 또는 인스턴스 검색…",                   // ko_kr
        "Befehle oder Instanzen suchen…",             // de_de
        "Rechercher des commandes ou des instances…", // fr_fr
        "Buscar comandos o instancias…",              // es_es
        "Pesquisar comandos ou instâncias…",          // pt_br
        "Поиск команд или экземпляров…",              // ru_ru
        "Komut veya örnek ara…",                      // tr_tr
        "Szukaj poleceń lub instancji…",              // pl_pl
        "Search commands or instances…",              // en_us
    ];

    pub fn search_failed_please_try_again() -> &'static str {
        pick(&TABLE_SEARCH_FAILED_PLEASE_TRY_AGAIN, active())
    }

    pub fn search_failed_please_try_again_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_FAILED_PLEASE_TRY_AGAIN, lang)
    }

    static TABLE_SEARCH_FAILED_PLEASE_TRY_AGAIN: [&str; Lang::COUNT] = [
        "搜索失败，请稍后重试",                            // zh_cn
        "搜尋失敗，請稍後重試",                            // zh_tw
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

    pub fn search_on_curseforge() -> &'static str {
        pick(&TABLE_SEARCH_ON_CURSEFORGE, active())
    }

    pub fn search_on_curseforge_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_ON_CURSEFORGE, lang)
    }

    static TABLE_SEARCH_ON_CURSEFORGE: [&str; Lang::COUNT] = [
        "在 CurseForge 搜索",        // zh_cn
        "在 CurseForge 搜尋",        // zh_tw
        "CurseForge で検索",         // ja_jp
        "CurseForge에서 검색",       // ko_kr
        "Auf CurseForge suchen",     // de_de
        "Rechercher sur CurseForge", // fr_fr
        "Buscar en CurseForge",      // es_es
        "Pesquisar no CurseForge",   // pt_br
        "Поиск в CurseForge",        // ru_ru
        "CurseForge'ta ara",         // tr_tr
        "Szukaj w CurseForge",       // pl_pl
        "Search on CurseForge",      // en_us
    ];

    pub fn search_on_curseforge_prompt() -> &'static str {
        pick(&TABLE_SEARCH_ON_CURSEFORGE_PROMPT, active())
    }

    pub fn search_on_curseforge_prompt_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_ON_CURSEFORGE_PROMPT, lang)
    }

    static TABLE_SEARCH_ON_CURSEFORGE_PROMPT: [&str; Lang::COUNT] = [
        "在 CurseForge 中搜索…",      // zh_cn
        "在 CurseForge 中搜尋…",      // zh_tw
        "CurseForge で検索…",         // ja_jp
        "CurseForge에서 검색…",       // ko_kr
        "Auf CurseForge suchen…",     // de_de
        "Rechercher sur CurseForge…", // fr_fr
        "Buscar en CurseForge…",      // es_es
        "Pesquisar no CurseForge…",   // pt_br
        "Поиск в CurseForge…",        // ru_ru
        "CurseForge'ta ara…",         // tr_tr
        "Szukaj w CurseForge…",       // pl_pl
        "Search on CurseForge…",      // en_us
    ];

    pub fn search_on_modrinth() -> &'static str {
        pick(&TABLE_SEARCH_ON_MODRINTH, active())
    }

    pub fn search_on_modrinth_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_ON_MODRINTH, lang)
    }

    static TABLE_SEARCH_ON_MODRINTH: [&str; Lang::COUNT] = [
        "在 Modrinth 搜索",        // zh_cn
        "在 Modrinth 搜尋",        // zh_tw
        "Modrinth で検索",         // ja_jp
        "Modrinth에서 검색",       // ko_kr
        "Auf Modrinth suchen",     // de_de
        "Rechercher sur Modrinth", // fr_fr
        "Buscar en Modrinth",      // es_es
        "Pesquisar no Modrinth",   // pt_br
        "Поиск в Modrinth",        // ru_ru
        "Modrinth'te ara",         // tr_tr
        "Szukaj w Modrinth",       // pl_pl
        "Search on Modrinth",      // en_us
    ];

    pub fn search_on_modrinth_prompt() -> &'static str {
        pick(&TABLE_SEARCH_ON_MODRINTH_PROMPT, active())
    }

    pub fn search_on_modrinth_prompt_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_ON_MODRINTH_PROMPT, lang)
    }

    static TABLE_SEARCH_ON_MODRINTH_PROMPT: [&str; Lang::COUNT] = [
        "在 Modrinth 中搜索…",      // zh_cn
        "在 Modrinth 中搜尋…",      // zh_tw
        "Modrinth で検索…",         // ja_jp
        "Modrinth에서 검색…",       // ko_kr
        "Auf Modrinth suchen…",     // de_de
        "Rechercher sur Modrinth…", // fr_fr
        "Buscar en Modrinth…",      // es_es
        "Pesquisar no Modrinth…",   // pt_br
        "Поиск в Modrinth…",        // ru_ru
        "Modrinth'te ara…",         // tr_tr
        "Szukaj w Modrinth…",       // pl_pl
        "Search on Modrinth…",      // en_us
    ];

    pub fn search_results() -> &'static str {
        pick(&TABLE_SEARCH_RESULTS, active())
    }

    pub fn search_results_in(lang: Lang) -> &'static str {
        pick(&TABLE_SEARCH_RESULTS, lang)
    }

    static TABLE_SEARCH_RESULTS: [&str; Lang::COUNT] = [
        "搜索结果",               // zh_cn
        "搜尋結果",               // zh_tw
        "検索結果",               // ja_jp
        "검색 결과",              // ko_kr
        "Suchergebnisse",         // de_de
        "Résultats de recherche", // fr_fr
        "Resultados de búsqueda", // es_es
        "Resultados da pesquisa", // pt_br
        "Результаты поиска",      // ru_ru
        "Arama sonuçları",        // tr_tr
        "Wyniki wyszukiwania",    // pl_pl
        "Search results",         // en_us
    ];

    pub fn select_an_instance_to_launch() -> &'static str {
        pick(&TABLE_SELECT_AN_INSTANCE_TO_LAUNCH, active())
    }

    pub fn select_an_instance_to_launch_in(lang: Lang) -> &'static str {
        pick(&TABLE_SELECT_AN_INSTANCE_TO_LAUNCH, lang)
    }

    static TABLE_SELECT_AN_INSTANCE_TO_LAUNCH: [&str; Lang::COUNT] = [
        "选择要启动的实例…",                      // zh_cn
        "選擇要啟動的實例…",                      // zh_tw
        "起動するインスタンスを選択…",            // ja_jp
        "실행할 인스턴스 선택…",                  // ko_kr
        "Instanz zum Starten auswählen…",         // de_de
        "Sélectionnez une instance à lancer…",    // fr_fr
        "Selecciona una instancia para iniciar…", // es_es
        "Selecione uma instância para iniciar…",  // pt_br
        "Выберите экземпляр для запуска…",        // ru_ru
        "Başlatılacak örneği seç…",               // tr_tr
        "Wybierz instancję do uruchomienia…",     // pl_pl
        "Select an instance to launch…",          // en_us
    ];

    pub fn shader() -> &'static str {
        pick(&TABLE_SHADER, active())
    }

    pub fn shader_in(lang: Lang) -> &'static str {
        pick(&TABLE_SHADER, lang)
    }

    static TABLE_SHADER: [&str; Lang::COUNT] = [
        "着色器",         // zh_cn
        "著色器",         // zh_tw
        "シェーダー",     // ja_jp
        "셰이더",         // ko_kr
        "Shader",         // de_de
        "Shader",         // fr_fr
        "Shader",         // es_es
        "Shader",         // pt_br
        "Шейдер",         // ru_ru
        "Gölgelendirici", // tr_tr
        "Shader",         // pl_pl
        "Shader",         // en_us
    ];

    pub fn type_keywords_to_search_on_curseforge() -> &'static str {
        pick(&TABLE_TYPE_LABELKEYWORDS_TO_SEARCH_ON_CURSEFORGE, active())
    }

    pub fn type_keywords_to_search_on_curseforge_in(lang: Lang) -> &'static str {
        pick(&TABLE_TYPE_LABELKEYWORDS_TO_SEARCH_ON_CURSEFORGE, lang)
    }

    static TABLE_TYPE_LABELKEYWORDS_TO_SEARCH_ON_CURSEFORGE: [&str; Lang::COUNT] = [
        "输入关键词以在 CurseForge 上搜索",                        // zh_cn
        "輸入關鍵字以在 CurseForge 上搜尋",                        // zh_tw
        "キーワードを入力して CurseForge で検索",                  // ja_jp
        "키워드를 입력하여 CurseForge에서 검색",                   // ko_kr
        "Tippe Stichwörter, um auf CurseForge zu suchen",          // de_de
        "Saisissez des mots-clés pour rechercher sur CurseForge",  // fr_fr
        "Escribe palabras clave para buscar en CurseForge",        // es_es
        "Digite palavras-chave para pesquisar no CurseForge",      // pt_br
        "Введите ключевые слова для поиска на CurseForge",         // ru_ru
        "CurseForge'ta arama yapmak için anahtar kelimeler girin", // tr_tr
        "Wpisz słowa kluczowe, aby wyszukać w CurseForge",         // pl_pl
        "Type keywords to search on CurseForge",                   // en_us
    ];

    pub fn type_keywords_to_search_on_modrinth() -> &'static str {
        pick(&TABLE_TYPE_LABELKEYWORDS_TO_SEARCH_ON_MODRINTH, active())
    }

    pub fn type_keywords_to_search_on_modrinth_in(lang: Lang) -> &'static str {
        pick(&TABLE_TYPE_LABELKEYWORDS_TO_SEARCH_ON_MODRINTH, lang)
    }

    static TABLE_TYPE_LABELKEYWORDS_TO_SEARCH_ON_MODRINTH: [&str; Lang::COUNT] = [
        "输入关键词以在 Modrinth 上搜索",                        // zh_cn
        "輸入關鍵字以在 Modrinth 上搜尋",                        // zh_tw
        "キーワードを入力して Modrinth で検索",                  // ja_jp
        "키워드를 입력하여 Modrinth에서 검색",                   // ko_kr
        "Tippe Stichwörter, um auf Modrinth zu suchen",          // de_de
        "Saisissez des mots-clés pour rechercher sur Modrinth",  // fr_fr
        "Escribe palabras clave para buscar en Modrinth",        // es_es
        "Digite palavras-chave para pesquisar no Modrinth",      // pt_br
        "Введите ключевые слова для поиска на Modrinth",         // ru_ru
        "Modrinth'te arama yapmak için anahtar kelimeler girin", // tr_tr
        "Wpisz słowa kluczowe, aby wyszukać w Modrinth",         // pl_pl
        "Type keywords to search on Modrinth",                   // en_us
    ];

    pub fn by() -> &'static str {
        pick(&TABLE_BY, active())
    }

    pub fn by_in(lang: Lang) -> &'static str {
        pick(&TABLE_BY, lang)
    }

    static TABLE_BY: [&str; Lang::COUNT] = [
        "作者：{}",      // zh_cn
        "作者：{}",      // zh_tw
        "作成者: {}",    // ja_jp
        "제작자: {}",    // ko_kr
        "von {}",        // de_de
        "par {}",        // fr_fr
        "por {}",        // es_es
        "por {}",        // pt_br
        "от {}",         // ru_ru
        "{} tarafından", // tr_tr
        "autor: {}",     // pl_pl
        "by {}",         // en_us
    ];
}
