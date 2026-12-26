// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The crash report prompt

/// CrashText strings.
pub mod crash_text {
    use super::super::{Lang, active, pick};

    pub fn n_32_bit_java_memory_limit() -> &'static str {
        pick(&TABLE_N_32_BIT_JAVA_MEMORY_LIMIT, active())
    }

    pub fn n_32_bit_java_memory_limit_in(lang: Lang) -> &'static str {
        pick(&TABLE_N_32_BIT_JAVA_MEMORY_LIMIT, lang)
    }

    static TABLE_N_32_BIT_JAVA_MEMORY_LIMIT: [&str; Lang::COUNT] = [
        "32 位 Java 内存限制",                  // zh_cn
        "32 位元 Java 記憶體限制",              // zh_tw
        "32 ビット Java のメモリ上限",          // ja_jp
        "32비트 Java 메모리 한도",              // ko_kr
        "32-Bit-Java-Speicherlimit",            // de_de
        "Limite de mémoire de Java 32 bits",    // fr_fr
        "Límite de memoria de Java de 32 bits", // es_es
        "Limite de memória do Java de 32 bits", // pt_br
        "Ограничение памяти 32-битной Java",    // ru_ru
        "32 bit Java bellek sınırı",            // tr_tr
        "Limit pamięci 32-bitowej Javy",        // pl_pl
        "32-bit Java memory limit",             // en_us
    ];

    pub fn block_caused_the_crash() -> &'static str {
        pick(&TABLE_BLOCK_CAUSED_THE_CRASH, active())
    }

    pub fn block_caused_the_crash_in(lang: Lang) -> &'static str {
        pick(&TABLE_BLOCK_CAUSED_THE_CRASH, lang)
    }

    static TABLE_BLOCK_CAUSED_THE_CRASH: [&str; Lang::COUNT] = [
        "方块导致了崩溃",                         // zh_cn
        "方塊導致了崩潰",                         // zh_tw
        "ブロックがクラッシュを引き起こしました", // ja_jp
        "블록이 충돌을 일으켰습니다",             // ko_kr
        "Ein Block hat den Absturz verursacht",   // de_de
        "Un bloc a provoqué le plantage",         // fr_fr
        "Un bloque provocó el bloqueo",           // es_es
        "Um bloco causou a falha",                // pt_br
        "Сбой вызван блоком",                     // ru_ru
        "Çökmeye bir blok neden oldu",            // tr_tr
        "Awarię spowodował blok",                 // pl_pl
        "Block caused the crash",                 // en_us
    ];

    pub fn conflicting_mods() -> &'static str {
        pick(&TABLE_CONFLICTING_MODS, active())
    }

    pub fn conflicting_mods_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONFLICTING_MODS, lang)
    }

    static TABLE_CONFLICTING_MODS: [&str; Lang::COUNT] = [
        "模组冲突",                // zh_cn
        "模組衝突",                // zh_tw
        "MOD の競合",              // ja_jp
        "모드 충돌",               // ko_kr
        "Konflikte zwischen Mods", // de_de
        "Mods en conflit",         // fr_fr
        "Mods en conflicto",       // es_es
        "Mods em conflito",        // pt_br
        "Конфликт модов",          // ru_ru
        "Çakışan modlar",          // tr_tr
        "Konflikt modów",          // pl_pl
        "Conflicting mods",        // en_us
    ];

    pub fn duplicate_forge_mods() -> &'static str {
        pick(&TABLE_DUPLICATE_FORGE_MODS, active())
    }

    pub fn duplicate_forge_mods_in(lang: Lang) -> &'static str {
        pick(&TABLE_DUPLICATE_FORGE_MODS, lang)
    }

    static TABLE_DUPLICATE_FORGE_MODS: [&str; Lang::COUNT] = [
        "重复的 Forge 模组",        // zh_cn
        "重複的 Forge 模組",        // zh_tw
        "重複した Forge MOD",       // ja_jp
        "중복된 Forge 모드",        // ko_kr
        "Doppelte Forge-Mods",      // de_de
        "Mods Forge en double",     // fr_fr
        "Mods de Forge duplicados", // es_es
        "Mods do Forge duplicados", // pt_br
        "Дублирующиеся моды Forge", // ru_ru
        "Yinelenen Forge modları",  // tr_tr
        "Zduplikowane mody Forge",  // pl_pl
        "Duplicate Forge mods",     // en_us
    ];

    pub fn duplicate_mods() -> &'static str {
        pick(&TABLE_DUPLICATE_MODS, active())
    }

    pub fn duplicate_mods_in(lang: Lang) -> &'static str {
        pick(&TABLE_DUPLICATE_MODS, lang)
    }

    static TABLE_DUPLICATE_MODS: [&str; Lang::COUNT] = [
        "重复的模组",         // zh_cn
        "重複的模組",         // zh_tw
        "重複した MOD",       // ja_jp
        "중복된 모드",        // ko_kr
        "Doppelte Mods",      // de_de
        "Mods en double",     // fr_fr
        "Mods duplicados",    // es_es
        "Mods duplicados",    // pt_br
        "Дублирующиеся моды", // ru_ru
        "Yinelenen modlar",   // tr_tr
        "Zduplikowane mody",  // pl_pl
        "Duplicate mods",     // en_us
    ];

    pub fn entity_caused_the_crash() -> &'static str {
        pick(&TABLE_ENTITY_CAUSED_THE_CRASH, active())
    }

    pub fn entity_caused_the_crash_in(lang: Lang) -> &'static str {
        pick(&TABLE_ENTITY_CAUSED_THE_CRASH, lang)
    }

    static TABLE_ENTITY_CAUSED_THE_CRASH: [&str; Lang::COUNT] = [
        "实体导致了崩溃",                             // zh_cn
        "實體導致了崩潰",                             // zh_tw
        "エンティティがクラッシュを引き起こしました", // ja_jp
        "엔터티가 충돌을 일으켰습니다",               // ko_kr
        "Eine Entität hat den Absturz verursacht",    // de_de
        "Une entité a provoqué le plantage",          // fr_fr
        "Una entidad provocó el bloqueo",             // es_es
        "Uma entidade causou a falha",                // pt_br
        "Сбой вызван сущностью",                      // ru_ru
        "Çökmeye bir varlık neden oldu",              // tr_tr
        "Awarię spowodowała encja",                   // pl_pl
        "Entity caused the crash",                    // en_us
    ];

    pub fn exit_code() -> &'static str {
        pick(&TABLE_EXIT_CODE, active())
    }

    pub fn exit_code_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXIT_CODE, lang)
    }

    static TABLE_EXIT_CODE: [&str; Lang::COUNT] = [
        "退出码：{}（{}）",          // zh_cn
        "退出碼：{}（{}）",          // zh_tw
        "終了コード: {}（{}）",      // ja_jp
        "종료 코드: {} ({})",        // ko_kr
        "Exit-Code: {} ({})",        // de_de
        "Code de sortie : {} ({})",  // fr_fr
        "Código de salida: {} ({})", // es_es
        "Código de saída: {} ({})",  // pt_br
        "Код выхода: {} ({})",       // ru_ru
        "Çıkış kodu: {} ({})",       // tr_tr
        "Kod wyjścia: {} ({})",      // pl_pl
        "Exit code: {} ({})",        // en_us
    ];

    pub fn exit() -> &'static str {
        pick(&TABLE_EXIT, active())
    }

    pub fn exit_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXIT, lang)
    }

    static TABLE_EXIT: [&str; Lang::COUNT] = [
        "退出原因：{}",    // zh_cn
        "結束原因：{}",    // zh_tw
        "終了理由: {}",    // ja_jp
        "종료 사유: {}",   // ko_kr
        "Beendet: {}",     // de_de
        "Sortie : {}",     // fr_fr
        "Salida: {}",      // es_es
        "Saída: {}",       // pt_br
        "Выход: {}",       // ru_ru
        "Çıkış: {}",       // tr_tr
        "Zakończenie: {}", // pl_pl
        "Exit: {}",        // en_us
    ];

    pub fn fabric_loader_0_12_incompatibility() -> &'static str {
        pick(&TABLE_FABRIC_LOADER_0_12_INCOMPATIBILITY, active())
    }

    pub fn fabric_loader_0_12_incompatibility_in(lang: Lang) -> &'static str {
        pick(&TABLE_FABRIC_LOADER_0_12_INCOMPATIBILITY, lang)
    }

    static TABLE_FABRIC_LOADER_0_12_INCOMPATIBILITY: [&str; Lang::COUNT] = [
        "Fabric Loader 0.12 不兼容",                 // zh_cn
        "Fabric Loader 0.12 不相容",                 // zh_tw
        "Fabric Loader 0.12 との互換性がありません", // ja_jp
        "Fabric Loader 0.12 호환성 문제",            // ko_kr
        "Fabric Loader 0.12 ist nicht kompatibel",   // de_de
        "Fabric Loader 0.12 incompatible",           // fr_fr
        "Fabric Loader 0.12 no es compatible",       // es_es
        "Fabric Loader 0.12 incompatível",           // pt_br
        "Fabric Loader 0.12 несовместим",            // ru_ru
        "Fabric Loader 0.12 uyumsuz",                // tr_tr
        "Fabric Loader 0.12 jest niezgodny",         // pl_pl
        "Fabric Loader 0.12 incompatibility",        // en_us
    ];

    pub fn fabric_mod_failed_to_load() -> &'static str {
        pick(&TABLE_FABRIC_MOD_FAILED_TO_LOAD, active())
    }

    pub fn fabric_mod_failed_to_load_in(lang: Lang) -> &'static str {
        pick(&TABLE_FABRIC_MOD_FAILED_TO_LOAD, lang)
    }

    static TABLE_FABRIC_MOD_FAILED_TO_LOAD: [&str; Lang::COUNT] = [
        "Fabric 模组加载失败",                    // zh_cn
        "Fabric 模組載入失敗",                    // zh_tw
        "Fabric MOD の読み込みに失敗しました",    // ja_jp
        "Fabric 모드를 불러오지 못했습니다",      // ko_kr
        "Fabric-Mod konnte nicht geladen werden", // de_de
        "Échec du chargement d'un mod Fabric",    // fr_fr
        "No se pudo cargar un mod de Fabric",     // es_es
        "Falha ao carregar um mod do Fabric",     // pt_br
        "Не удалось загрузить мод Fabric",        // ru_ru
        "Fabric modu yüklenemedi",                // tr_tr
        "Nie udało się załadować moda Fabric",    // pl_pl
        "Fabric mod failed to load",              // en_us
    ];

    pub fn fabric_mod_warnings() -> &'static str {
        pick(&TABLE_FABRIC_MOD_WARNINGS, active())
    }

    pub fn fabric_mod_warnings_in(lang: Lang) -> &'static str {
        pick(&TABLE_FABRIC_MOD_WARNINGS, lang)
    }

    static TABLE_FABRIC_MOD_WARNINGS: [&str; Lang::COUNT] = [
        "Fabric 模组警告",                // zh_cn
        "Fabric 模組警告",                // zh_tw
        "Fabric MOD の警告",              // ja_jp
        "Fabric 모드 경고",               // ko_kr
        "Fabric-Mod-Warnungen",           // de_de
        "Avertissements de mods Fabric",  // fr_fr
        "Advertencias de mods de Fabric", // es_es
        "Avisos de mods do Fabric",       // pt_br
        "Предупреждения модов Fabric",    // ru_ru
        "Fabric mod uyarıları",           // tr_tr
        "Ostrzeżenia modów Fabric",       // pl_pl
        "Fabric mod warnings",            // en_us
    ];

    pub fn file_already_exists() -> &'static str {
        pick(&TABLE_FILE_ALREADY_EXISTS, active())
    }

    pub fn file_already_exists_in(lang: Lang) -> &'static str {
        pick(&TABLE_FILE_ALREADY_EXISTS, lang)
    }

    static TABLE_FILE_ALREADY_EXISTS: [&str; Lang::COUNT] = [
        "文件已存在",               // zh_cn
        "檔案已存在",               // zh_tw
        "ファイルは既に存在します", // ja_jp
        "파일이 이미 존재합니다",   // ko_kr
        "Datei existiert bereits",  // de_de
        "Le fichier existe déjà",   // fr_fr
        "El archivo ya existe",     // es_es
        "O arquivo já existe",      // pt_br
        "Файл уже существует",      // ru_ru
        "Dosya zaten var",          // tr_tr
        "Plik już istnieje",        // pl_pl
        "File already exists",      // en_us
    ];

    pub fn forest_mod_conflicts_with_optifine() -> &'static str {
        pick(&TABLE_FOREST_MOD_CONFLICTS_WITH_OPTIFINE, active())
    }

    pub fn forest_mod_conflicts_with_optifine_in(lang: Lang) -> &'static str {
        pick(&TABLE_FOREST_MOD_CONFLICTS_WITH_OPTIFINE, lang)
    }

    static TABLE_FOREST_MOD_CONFLICTS_WITH_OPTIFINE: [&str; Lang::COUNT] = [
        "Forest 模组与 OptiFine 冲突",                   // zh_cn
        "Forest 模組與 OptiFine 衝突",                   // zh_tw
        "Forest MOD が OptiFine と競合します",           // ja_jp
        "Forest 모드가 OptiFine과 충돌합니다",           // ko_kr
        "Forest-Mod steht im Konflikt mit OptiFine",     // de_de
        "Le mod Forest entre en conflit avec OptiFine",  // fr_fr
        "El mod Forest entra en conflicto con OptiFine", // es_es
        "O mod Forest entra em conflito com OptiFine",   // pt_br
        "Мод Forest конфликтует с OptiFine",             // ru_ru
        "Forest modu OptiFine ile çakışıyor",            // tr_tr
        "Mod Forest koliduje z OptiFine",                // pl_pl
        "Forest mod conflicts with OptiFine",            // en_us
    ];

    pub fn forge_and_java_incompatibility() -> &'static str {
        pick(&TABLE_FORGE_AND_JAVA_INCOMPATIBILITY, active())
    }

    pub fn forge_and_java_incompatibility_in(lang: Lang) -> &'static str {
        pick(&TABLE_FORGE_AND_JAVA_INCOMPATIBILITY, lang)
    }

    static TABLE_FORGE_AND_JAVA_INCOMPATIBILITY: [&str; Lang::COUNT] = [
        "Forge 与 Java 不兼容",                 // zh_cn
        "Forge 與 Java 不相容",                 // zh_tw
        "Forge と Java の互換性がありません",   // ja_jp
        "Forge와 Java 호환성 문제",             // ko_kr
        "Forge und Java sind nicht kompatibel", // de_de
        "Incompatibilité entre Forge et Java",  // fr_fr
        "Incompatibilidad entre Forge y Java",  // es_es
        "Incompatibilidade entre Forge e Java", // pt_br
        "Несовместимость Forge и Java",         // ru_ru
        "Forge ve Java uyumsuz",                // tr_tr
        "Niezgodność Forge z Javą",             // pl_pl
        "Forge and Java incompatibility",       // en_us
    ];

    pub fn forge_installed_twice() -> &'static str {
        pick(&TABLE_FORGE_INSTALLED_TWICE, active())
    }

    pub fn forge_installed_twice_in(lang: Lang) -> &'static str {
        pick(&TABLE_FORGE_INSTALLED_TWICE, lang)
    }

    static TABLE_FORGE_INSTALLED_TWICE: [&str; Lang::COUNT] = [
        "重复安装 Forge",                         // zh_cn
        "重複安裝 Forge",                         // zh_tw
        "Forge が二重にインストールされています", // ja_jp
        "Forge가 두 번 설치되었습니다",           // ko_kr
        "Forge ist doppelt installiert",          // de_de
        "Forge est installé deux fois",           // fr_fr
        "Forge está instalado dos veces",         // es_es
        "O Forge está instalado duas vezes",      // pt_br
        "Forge установлен дважды",                // ru_ru
        "Forge iki kez kurulmuş",                 // tr_tr
        "Forge jest zainstalowany dwukrotnie",    // pl_pl
        "Forge installed twice",                  // en_us
    ];

    pub fn forge_mod_dependency_problem() -> &'static str {
        pick(&TABLE_FORGE_MOD_DEPENDENCY_PROBLEM, active())
    }

    pub fn forge_mod_dependency_problem_in(lang: Lang) -> &'static str {
        pick(&TABLE_FORGE_MOD_DEPENDENCY_PROBLEM, lang)
    }

    static TABLE_FORGE_MOD_DEPENDENCY_PROBLEM: [&str; Lang::COUNT] = [
        "Forge 模组依赖问题",                       // zh_cn
        "Forge 模組相依性問題",                     // zh_tw
        "Forge MOD の依存関係の問題",               // ja_jp
        "Forge 모드 의존성 문제",                   // ko_kr
        "Problem mit Forge-Mod-Abhängigkeiten",     // de_de
        "Problème de dépendance de mod Forge",      // fr_fr
        "Problema de dependencia de mods de Forge", // es_es
        "Problema de dependência de mods do Forge", // pt_br
        "Проблема с зависимостями модов Forge",     // ru_ru
        "Forge mod bağımlılığı sorunu",             // tr_tr
        "Problem z zależnościami modów Forge",      // pl_pl
        "Forge mod dependency problem",             // en_us
    ];

    pub fn forge_mod_failed_to_load() -> &'static str {
        pick(&TABLE_FORGE_MOD_FAILED_TO_LOAD, active())
    }

    pub fn forge_mod_failed_to_load_in(lang: Lang) -> &'static str {
        pick(&TABLE_FORGE_MOD_FAILED_TO_LOAD, lang)
    }

    static TABLE_FORGE_MOD_FAILED_TO_LOAD: [&str; Lang::COUNT] = [
        "Forge 模组加载失败",                    // zh_cn
        "Forge 模組載入失敗",                    // zh_tw
        "Forge MOD の読み込みに失敗しました",    // ja_jp
        "Forge 모드를 불러오지 못했습니다",      // ko_kr
        "Forge-Mod konnte nicht geladen werden", // de_de
        "Échec du chargement d'un mod Forge",    // fr_fr
        "No se pudo cargar un mod de Forge",     // es_es
        "Falha ao carregar um mod do Forge",     // pt_br
        "Не удалось загрузить мод Forge",        // ru_ru
        "Forge modu yüklenemedi",                // tr_tr
        "Nie udało się załadować moda Forge",    // pl_pl
        "Forge mod failed to load",              // en_us
    ];

    pub fn forge_reported_an_error() -> &'static str {
        pick(&TABLE_FORGE_REPORTED_AN_ERROR, active())
    }

    pub fn forge_reported_an_error_in(lang: Lang) -> &'static str {
        pick(&TABLE_FORGE_REPORTED_AN_ERROR, lang)
    }

    static TABLE_FORGE_REPORTED_AN_ERROR: [&str; Lang::COUNT] = [
        "Forge 报告了一个错误",            // zh_cn
        "Forge 回報了一個錯誤",            // zh_tw
        "Forge がエラーを報告しました",    // ja_jp
        "Forge가 오류를 보고했습니다",     // ko_kr
        "Forge hat einen Fehler gemeldet", // de_de
        "Forge a signalé une erreur",      // fr_fr
        "Forge informó de un error",       // es_es
        "O Forge relatou um erro",         // pt_br
        "Forge сообщил об ошибке",         // ru_ru
        "Forge bir hata bildirdi",         // tr_tr
        "Forge zgłosił błąd",              // pl_pl
        "Forge reported an error",         // en_us
    ];

    pub fn game_files_changed() -> &'static str {
        pick(&TABLE_GAME_FILES_CHANGED, active())
    }

    pub fn game_files_changed_in(lang: Lang) -> &'static str {
        pick(&TABLE_GAME_FILES_CHANGED, lang)
    }

    static TABLE_GAME_FILES_CHANGED: [&str; Lang::COUNT] = [
        "游戏文件已更改",                       // zh_cn
        "遊戲檔案已變更",                       // zh_tw
        "ゲームファイルが変更されています",     // ja_jp
        "게임 파일이 변경되었습니다",           // ko_kr
        "Spieldateien wurden geändert",         // de_de
        "Les fichiers du jeu ont été modifiés", // fr_fr
        "Se han modificado archivos del juego", // es_es
        "Os arquivos do jogo foram alterados",  // pt_br
        "Файлы игры были изменены",             // ru_ru
        "Oyun dosyaları değişti",               // tr_tr
        "Pliki gry zostały zmienione",          // pl_pl
        "Game files changed",                   // en_us
    ];

    pub fn graphics_driver_problem() -> &'static str {
        pick(&TABLE_GRAPHICS_DRIVER_PROBLEM, active())
    }

    pub fn graphics_driver_problem_in(lang: Lang) -> &'static str {
        pick(&TABLE_GRAPHICS_DRIVER_PROBLEM, lang)
    }

    static TABLE_GRAPHICS_DRIVER_PROBLEM: [&str; Lang::COUNT] = [
        "显卡驱动问题",                        // zh_cn
        "顯示卡驅動程式問題",                  // zh_tw
        "グラフィックドライバの問題",          // ja_jp
        "그래픽 드라이버 문제",                // ko_kr
        "Problem mit dem Grafiktreiber",       // de_de
        "Problème de pilote graphique",        // fr_fr
        "Problema con el controlador gráfico", // es_es
        "Problema no driver de vídeo",         // pt_br
        "Проблема с графическим драйвером",    // ru_ru
        "Grafik sürücüsü sorunu",              // tr_tr
        "Problem ze sterownikiem grafiki",     // pl_pl
        "Graphics driver problem",             // en_us
    ];

    pub fn heap_ram() -> &'static str {
        pick(&TABLE_HEAP_RAM, active())
    }

    pub fn heap_ram_in(lang: Lang) -> &'static str {
        pick(&TABLE_HEAP_RAM, lang)
    }

    static TABLE_HEAP_RAM: [&str; Lang::COUNT] = [
        "堆内存 / 总内存",     // zh_cn
        "堆記憶體 / 總記憶體", // zh_tw
        "ヒープ / メモリ",     // ja_jp
        "힙 / 메모리",         // ko_kr
        "Heap / RAM",          // de_de
        "Tas / RAM",           // fr_fr
        "Montón / RAM",        // es_es
        "Heap / RAM",          // pt_br
        "Куча / ОЗУ",          // ru_ru
        "Yığın / RAM",         // tr_tr
        "Sterta / RAM",        // pl_pl
        "Heap / RAM",          // en_us
    ];

    pub fn illegal_access_in_a_mod() -> &'static str {
        pick(&TABLE_ILLEGAL_ACCESS_IN_A_MOD, active())
    }

    pub fn illegal_access_in_a_mod_in(lang: Lang) -> &'static str {
        pick(&TABLE_ILLEGAL_ACCESS_IN_A_MOD, lang)
    }

    static TABLE_ILLEGAL_ACCESS_IN_A_MOD: [&str; Lang::COUNT] = [
        "模组中的非法访问",                  // zh_cn
        "模組中的非法存取",                  // zh_tw
        "MOD での不正アクセス",              // ja_jp
        "모드의 불법 접근",                  // ko_kr
        "Unzulässiger Zugriff in einem Mod", // de_de
        "Accès illégal dans un mod",         // fr_fr
        "Acceso ilegal en un mod",           // es_es
        "Acesso ilegal em um mod",           // pt_br
        "Недопустимый доступ в моде",        // ru_ru
        "Bir modda geçersiz erişim",         // tr_tr
        "Nielegalny dostęp w modzie",        // pl_pl
        "Illegal access in a mod",           // en_us
    ];

    pub fn incomplete_forge_installation() -> &'static str {
        pick(&TABLE_INCOMPLETE_FORGE_INSTALLATION, active())
    }

    pub fn incomplete_forge_installation_in(lang: Lang) -> &'static str {
        pick(&TABLE_INCOMPLETE_FORGE_INSTALLATION, lang)
    }

    static TABLE_INCOMPLETE_FORGE_INSTALLATION: [&str; Lang::COUNT] = [
        "Forge 安装不完整",                  // zh_cn
        "Forge 安裝不完整",                  // zh_tw
        "Forge のインストールが不完全です",  // ja_jp
        "Forge 설치가 불완전합니다",         // ko_kr
        "Unvollständige Forge-Installation", // de_de
        "Installation de Forge incomplète",  // fr_fr
        "Instalación de Forge incompleta",   // es_es
        "Instalação do Forge incompleta",    // pt_br
        "Неполная установка Forge",          // ru_ru
        "Forge kurulumu eksik",              // tr_tr
        "Niekompletna instalacja Forge",     // pl_pl
        "Incomplete Forge installation",     // en_us
    ];

    pub fn invalid_mod_filename() -> &'static str {
        pick(&TABLE_INVALID_MOD_FILENAME, active())
    }

    pub fn invalid_mod_filename_in(lang: Lang) -> &'static str {
        pick(&TABLE_INVALID_MOD_FILENAME, lang)
    }

    static TABLE_INVALID_MOD_FILENAME: [&str; Lang::COUNT] = [
        "模组文件名无效",                     // zh_cn
        "模組檔名無效",                       // zh_tw
        "MOD のファイル名が無効です",         // ja_jp
        "모드 파일 이름이 잘못되었습니다",    // ko_kr
        "Ungültiger Mod-Dateiname",           // de_de
        "Nom de fichier de mod non valide",   // fr_fr
        "Nombre de archivo de mod no válido", // es_es
        "Nome de arquivo de mod inválido",    // pt_br
        "Недопустимое имя файла мода",        // ru_ru
        "Geçersiz mod dosya adı",             // tr_tr
        "Nieprawidłowa nazwa pliku moda",     // pl_pl
        "Invalid mod filename",               // en_us
    ];

    pub fn jvm_error() -> &'static str {
        pick(&TABLE_JVM_ERROR, active())
    }

    pub fn jvm_error_in(lang: Lang) -> &'static str {
        pick(&TABLE_JVM_ERROR, lang)
    }

    static TABLE_JVM_ERROR: [&str; Lang::COUNT] = [
        "JVM 错误",     // zh_cn
        "JVM 錯誤",     // zh_tw
        "JVM エラー",   // ja_jp
        "JVM 오류",     // ko_kr
        "JVM-Fehler",   // de_de
        "Erreur JVM",   // fr_fr
        "Error de JVM", // es_es
        "Erro da JVM",  // pt_br
        "Ошибка JVM",   // ru_ru
        "JVM hatası",   // tr_tr
        "Błąd JVM",     // pl_pl
        "JVM error",    // en_us
    ];

    pub fn jade_conflicts_with_optifine() -> &'static str {
        pick(&TABLE_JADE_CONFLICTS_WITH_OPTIFINE, active())
    }

    pub fn jade_conflicts_with_optifine_in(lang: Lang) -> &'static str {
        pick(&TABLE_JADE_CONFLICTS_WITH_OPTIFINE, lang)
    }

    static TABLE_JADE_CONFLICTS_WITH_OPTIFINE: [&str; Lang::COUNT] = [
        "Jade 与 OptiFine 冲突",                // zh_cn
        "Jade 與 OptiFine 衝突",                // zh_tw
        "Jade が OptiFine と競合します",        // ja_jp
        "Jade가 OptiFine과 충돌합니다",         // ko_kr
        "Jade steht im Konflikt mit OptiFine",  // de_de
        "Jade entre en conflit avec OptiFine",  // fr_fr
        "Jade entra en conflicto con OptiFine", // es_es
        "Jade entra em conflito com OptiFine",  // pt_br
        "Jade конфликтует с OptiFine",          // ru_ru
        "Jade, OptiFine ile çakışıyor",         // tr_tr
        "Jade koliduje z OptiFine",             // pl_pl
        "Jade conflicts with OptiFine",         // en_us
    ];

    pub fn java_11_is_required() -> &'static str {
        pick(&TABLE_JAVA_11_IS_REQUIRED, active())
    }

    pub fn java_11_is_required_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAVA_11_IS_REQUIRED, lang)
    }

    static TABLE_JAVA_11_IS_REQUIRED: [&str; Lang::COUNT] = [
        "需要 Java 11",          // zh_cn
        "需要 Java 11",          // zh_tw
        "Java 11 が必要です",    // ja_jp
        "Java 11이 필요합니다",  // ko_kr
        "Java 11 wird benötigt", // de_de
        "Java 11 est requis",    // fr_fr
        "Se requiere Java 11",   // es_es
        "Java 11 é necessário",  // pt_br
        "Требуется Java 11",     // ru_ru
        "Java 11 gerekli",       // tr_tr
        "Wymagana jest Java 11", // pl_pl
        "Java 11 is required",   // en_us
    ];

    pub fn java_is_too_new() -> &'static str {
        pick(&TABLE_JAVA_IS_TOO_NEW, active())
    }

    pub fn java_is_too_new_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAVA_IS_TOO_NEW, lang)
    }

    static TABLE_JAVA_IS_TOO_NEW: [&str; Lang::COUNT] = [
        "Java 版本过新",              // zh_cn
        "Java 版本過新",              // zh_tw
        "Java が新しすぎます",        // ja_jp
        "Java가 너무 최신입니다",     // ko_kr
        "Java ist zu neu",            // de_de
        "Java est trop récent",       // fr_fr
        "Java es demasiado reciente", // es_es
        "Java é muito recente",       // pt_br
        "Java слишком новая",         // ru_ru
        "Java çok yeni",              // tr_tr
        "Java jest zbyt nowa",        // pl_pl
        "Java is too new",            // en_us
    ];

    pub fn java_is_too_old() -> &'static str {
        pick(&TABLE_JAVA_IS_TOO_OLD, active())
    }

    pub fn java_is_too_old_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAVA_IS_TOO_OLD, lang)
    }

    static TABLE_JAVA_IS_TOO_OLD: [&str; Lang::COUNT] = [
        "Java 版本过旧",              // zh_cn
        "Java 版本過舊",              // zh_tw
        "Java が古すぎます",          // ja_jp
        "Java가 너무 오래되었습니다", // ko_kr
        "Java ist zu alt",            // de_de
        "Java est trop ancien",       // fr_fr
        "Java es demasiado antiguo",  // es_es
        "Java é muito antigo",        // pt_br
        "Java слишком старая",        // ru_ru
        "Java çok eski",              // tr_tr
        "Java jest zbyt stara",       // pl_pl
        "Java is too old",            // en_us
    ];

    pub fn java_version() -> &'static str {
        pick(&TABLE_JAVA_VERSION, active())
    }

    pub fn java_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAVA_VERSION, lang)
    }

    static TABLE_JAVA_VERSION: [&str; Lang::COUNT] = [
        "Java 版本",       // zh_cn
        "Java 版本",       // zh_tw
        "Java バージョン", // ja_jp
        "Java 버전",       // ko_kr
        "Java-Version",    // de_de
        "Version de Java", // fr_fr
        "Versión de Java", // es_es
        "Versão do Java",  // pt_br
        "Версия Java",     // ru_ru
        "Java sürümü",     // tr_tr
        "Wersja Javy",     // pl_pl
        "Java version",    // en_us
    ];

    pub fn java_version_is_too_new() -> &'static str {
        pick(&TABLE_JAVA_VERSION_IS_TOO_NEW, active())
    }

    pub fn java_version_is_too_new_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAVA_VERSION_IS_TOO_NEW, lang)
    }

    static TABLE_JAVA_VERSION_IS_TOO_NEW: [&str; Lang::COUNT] = [
        "Java 版本过新",                            // zh_cn
        "Java 版本過新",                            // zh_tw
        "Java のバージョンが新しすぎます",          // ja_jp
        "Java 버전이 너무 최신입니다",              // ko_kr
        "Java-Version ist zu neu",                  // de_de
        "Version de Java trop récente",             // fr_fr
        "La versión de Java es demasiado reciente", // es_es
        "A versão do Java é muito recente",         // pt_br
        "Слишком новая версия Java",                // ru_ru
        "Java sürümü çok yeni",                     // tr_tr
        "Wersja Javy jest zbyt nowa",               // pl_pl
        "Java version is too new",                  // en_us
    ];

    pub fn launcher_version() -> &'static str {
        pick(&TABLE_LAUNCHER_VERSION, active())
    }

    pub fn launcher_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAUNCHER_VERSION, lang)
    }

    static TABLE_LAUNCHER_VERSION: [&str; Lang::COUNT] = [
        "启动器版本",             // zh_cn
        "啟動器版本",             // zh_tw
        "ランチャーのバージョン", // ja_jp
        "런처 버전",              // ko_kr
        "Launcher-Version",       // de_de
        "Version du lanceur",     // fr_fr
        "Versión del lanzador",   // es_es
        "Versão do launcher",     // pt_br
        "Версия лаунчера",        // ru_ru
        "Başlatıcı sürümü",       // tr_tr
        "Wersja launchera",       // pl_pl
        "Launcher version",       // en_us
    ];

    pub fn manually_triggered_debug_crash() -> &'static str {
        pick(&TABLE_MANUALLY_TRIGGERED_DEBUG_CRASH, active())
    }

    pub fn manually_triggered_debug_crash_in(lang: Lang) -> &'static str {
        pick(&TABLE_MANUALLY_TRIGGERED_DEBUG_CRASH, lang)
    }

    static TABLE_MANUALLY_TRIGGERED_DEBUG_CRASH: [&str; Lang::COUNT] = [
        "手动触发的调试崩溃",                          // zh_cn
        "手動觸發的偵錯崩潰",                          // zh_tw
        "手動で発生させたデバッグクラッシュ",          // ja_jp
        "수동으로 발생시킨 디버그 충돌",               // ko_kr
        "Manuell ausgelöster Debug-Absturz",           // de_de
        "Plantage de débogage déclenché manuellement", // fr_fr
        "Bloqueo de depuración provocado manualmente", // es_es
        "Falha de depuração acionada manualmente",     // pt_br
        "Сбой отладки, вызванный вручную",             // ru_ru
        "Elle tetiklenen hata ayıklama çökmesi",       // tr_tr
        "Ręcznie wywołana awaria debugowania",         // pl_pl
        "Manually triggered debug crash",              // en_us
    ];

    pub fn memory_exhausted() -> &'static str {
        pick(&TABLE_MEMORY_EXHAUSTED, active())
    }

    pub fn memory_exhausted_in(lang: Lang) -> &'static str {
        pick(&TABLE_MEMORY_EXHAUSTED, lang)
    }

    static TABLE_MEMORY_EXHAUSTED: [&str; Lang::COUNT] = [
        "内存耗尽",                  // zh_cn
        "記憶體耗盡",                // zh_tw
        "メモリを使い果たしました",  // ja_jp
        "메모리가 고갈되었습니다",   // ko_kr
        "Arbeitsspeicher erschöpft", // de_de
        "Mémoire épuisée",           // fr_fr
        "Memoria agotada",           // es_es
        "Memória esgotada",          // pt_br
        "Память исчерпана",          // ru_ru
        "Bellek tükendi",            // tr_tr
        "Pamięć wyczerpana",         // pl_pl
        "Memory exhausted",          // en_us
    ];

    pub fn missing_class_in_a_mod() -> &'static str {
        pick(&TABLE_MISSING_CLASS_IN_A_MOD, active())
    }

    pub fn missing_class_in_a_mod_in(lang: Lang) -> &'static str {
        pick(&TABLE_MISSING_CLASS_IN_A_MOD, lang)
    }

    static TABLE_MISSING_CLASS_IN_A_MOD: [&str; Lang::COUNT] = [
        "模组中缺少类",                 // zh_cn
        "模組中缺少類別",               // zh_tw
        "MOD にクラスがありません",     // ja_jp
        "모드에 클래스가 없습니다",     // ko_kr
        "Fehlende Klasse in einem Mod", // de_de
        "Classe manquante dans un mod", // fr_fr
        "Falta una clase en un mod",    // es_es
        "Classe ausente em um mod",     // pt_br
        "В моде отсутствует класс",     // ru_ru
        "Bir modda eksik sınıf",        // tr_tr
        "Brak klasy w modzie",          // pl_pl
        "Missing class in a mod",       // en_us
    ];

    pub fn missing_method_in_a_mod() -> &'static str {
        pick(&TABLE_MISSING_METHOD_IN_A_MOD, active())
    }

    pub fn missing_method_in_a_mod_in(lang: Lang) -> &'static str {
        pick(&TABLE_MISSING_METHOD_IN_A_MOD, lang)
    }

    static TABLE_MISSING_METHOD_IN_A_MOD: [&str; Lang::COUNT] = [
        "模组中缺少方法",                // zh_cn
        "模組中缺少方法",                // zh_tw
        "MOD にメソッドがありません",    // ja_jp
        "모드에 메서드가 없습니다",      // ko_kr
        "Fehlende Methode in einem Mod", // de_de
        "Méthode manquante dans un mod", // fr_fr
        "Falta un método en un mod",     // es_es
        "Método ausente em um mod",      // pt_br
        "В моде отсутствует метод",      // ru_ru
        "Bir modda eksik yöntem",        // tr_tr
        "Brak metody w modzie",          // pl_pl
        "Missing method in a mod",       // en_us
    ];

    pub fn missing_mod_dependency() -> &'static str {
        pick(&TABLE_MISSING_MOD_DEPENDENCY, active())
    }

    pub fn missing_mod_dependency_in(lang: Lang) -> &'static str {
        pick(&TABLE_MISSING_MOD_DEPENDENCY, lang)
    }

    static TABLE_MISSING_MOD_DEPENDENCY: [&str; Lang::COUNT] = [
        "缺少模组依赖",                   // zh_cn
        "缺少模組相依性",                 // zh_tw
        "MOD の依存関係が不足しています", // ja_jp
        "모드 의존성이 누락되었습니다",   // ko_kr
        "Fehlende Mod-Abhängigkeit",      // de_de
        "Dépendance de mod manquante",    // fr_fr
        "Falta una dependencia de mod",   // es_es
        "Dependência de mod ausente",     // pt_br
        "Отсутствует зависимость мода",   // ru_ru
        "Eksik mod bağımlılığı",          // tr_tr
        "Brak zależności moda",           // pl_pl
        "Missing mod dependency",         // en_us
    ];

    pub fn missing_native_library() -> &'static str {
        pick(&TABLE_MISSING_NATIVE_LIBRARY, active())
    }

    pub fn missing_native_library_in(lang: Lang) -> &'static str {
        pick(&TABLE_MISSING_NATIVE_LIBRARY, lang)
    }

    static TABLE_MISSING_NATIVE_LIBRARY: [&str; Lang::COUNT] = [
        "缺少本地库",                       // zh_cn
        "缺少原生程式庫",                   // zh_tw
        "ネイティブライブラリがありません", // ja_jp
        "네이티브 라이브러리가 없습니다",   // ko_kr
        "Fehlende native Bibliothek",       // de_de
        "Bibliothèque native manquante",    // fr_fr
        "Falta una biblioteca nativa",      // es_es
        "Biblioteca nativa ausente",        // pt_br
        "Отсутствует нативная библиотека",  // ru_ru
        "Eksik yerel kitaplık",             // tr_tr
        "Brak biblioteki natywnej",         // pl_pl
        "Missing native library",           // en_us
    ];

    pub fn mixin_could_not_be_applied() -> &'static str {
        pick(&TABLE_MIXIN_COULD_NOT_BE_APPLIED, active())
    }

    pub fn mixin_could_not_be_applied_in(lang: Lang) -> &'static str {
        pick(&TABLE_MIXIN_COULD_NOT_BE_APPLIED, lang)
    }

    static TABLE_MIXIN_COULD_NOT_BE_APPLIED: [&str; Lang::COUNT] = [
        "无法应用 Mixin",                       // zh_cn
        "無法套用 Mixin",                       // zh_tw
        "Mixin を適用できませんでした",         // ja_jp
        "Mixin을 적용하지 못했습니다",          // ko_kr
        "Mixin konnte nicht angewendet werden", // de_de
        "Impossible d'appliquer le Mixin",      // fr_fr
        "No se pudo aplicar el Mixin",          // es_es
        "Não foi possível aplicar o Mixin",     // pt_br
        "Не удалось применить Mixin",           // ru_ru
        "Mixin uygulanamadı",                   // tr_tr
        "Nie udało się zastosować Mixin",       // pl_pl
        "Mixin could not be applied",           // en_us
    ];

    pub fn mixin_injection_failed() -> &'static str {
        pick(&TABLE_MIXIN_INJECTION_FAILED, active())
    }

    pub fn mixin_injection_failed_in(lang: Lang) -> &'static str {
        pick(&TABLE_MIXIN_INJECTION_FAILED, lang)
    }

    static TABLE_MIXIN_INJECTION_FAILED: [&str; Lang::COUNT] = [
        "Mixin 注入失败",                       // zh_cn
        "Mixin 注入失敗",                       // zh_tw
        "Mixin の注入に失敗しました",           // ja_jp
        "Mixin 주입이 실패했습니다",            // ko_kr
        "Mixin-Injektion fehlgeschlagen",       // de_de
        "Échec de l'injection Mixin",           // fr_fr
        "Error en la inyección de Mixin",       // es_es
        "Falha na injeção do Mixin",            // pt_br
        "Ошибка внедрения Mixin",               // ru_ru
        "Mixin enjeksiyonu başarısız",          // tr_tr
        "Wstrzyknięcie Mixin nie powiodło się", // pl_pl
        "Mixin injection failed",               // en_us
    ];

    pub fn mixinbootstrap_is_missing() -> &'static str {
        pick(&TABLE_MIXINBOOTSTRAP_IS_MISSING, active())
    }

    pub fn mixinbootstrap_is_missing_in(lang: Lang) -> &'static str {
        pick(&TABLE_MIXINBOOTSTRAP_IS_MISSING, lang)
    }

    static TABLE_MIXINBOOTSTRAP_IS_MISSING: [&str; Lang::COUNT] = [
        "缺少 MixinBootstrap",         // zh_cn
        "缺少 MixinBootstrap",         // zh_tw
        "MixinBootstrap がありません", // ja_jp
        "MixinBootstrap이 없습니다",   // ko_kr
        "MixinBootstrap fehlt",        // de_de
        "MixinBootstrap est manquant", // fr_fr
        "Falta MixinBootstrap",        // es_es
        "MixinBootstrap está ausente", // pt_br
        "Отсутствует MixinBootstrap",  // ru_ru
        "MixinBootstrap eksik",        // tr_tr
        "Brak MixinBootstrap",         // pl_pl
        "MixinBootstrap is missing",   // en_us
    ];

    pub fn mod_collection_cannot_be_resolved() -> &'static str {
        pick(&TABLE_MOD_ITEMCOLLECTION_CANNOT_BE_RESOLVED, active())
    }

    pub fn mod_collection_cannot_be_resolved_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMCOLLECTION_CANNOT_BE_RESOLVED, lang)
    }

    static TABLE_MOD_ITEMCOLLECTION_CANNOT_BE_RESOLVED: [&str; Lang::COUNT] = [
        "无法解析模组集合",                             // zh_cn
        "無法解析模組集合",                             // zh_tw
        "MOD コレクションを解決できません",             // ja_jp
        "모드 컬렉션을 확인할 수 없습니다",             // ko_kr
        "Mod-Sammlung kann nicht aufgelöst werden",     // de_de
        "Impossible de résoudre la collection de mods", // fr_fr
        "No se puede resolver la colección de mods",    // es_es
        "Não é possível resolver a coleção de mods",    // pt_br
        "Не удалось разрешить набор модов",             // ru_ru
        "Mod koleksiyonu çözümlenemiyor",               // tr_tr
        "Nie można rozwiązać kolekcji modów",           // pl_pl
        "Mod collection cannot be resolved",            // en_us
    ];

    pub fn mod_config_could_not_be_read() -> &'static str {
        pick(&TABLE_MOD_ITEMCONFIG_COULD_NOT_BE_READ, active())
    }

    pub fn mod_config_could_not_be_read_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMCONFIG_COULD_NOT_BE_READ, lang)
    }

    static TABLE_MOD_ITEMCONFIG_COULD_NOT_BE_READ: [&str; Lang::COUNT] = [
        "无法读取模组配置",                              // zh_cn
        "無法讀取模組設定",                              // zh_tw
        "MOD の設定を読み込めませんでした",              // ja_jp
        "모드 설정을 읽지 못했습니다",                   // ko_kr
        "Mod-Konfiguration konnte nicht gelesen werden", // de_de
        "Impossible de lire la configuration du mod",    // fr_fr
        "No se pudo leer la configuración del mod",      // es_es
        "Não foi possível ler a configuração do mod",    // pt_br
        "Не удалось прочитать конфигурацию мода",        // ru_ru
        "Mod yapılandırması okunamadı",                  // tr_tr
        "Nie udało się odczytać konfiguracji moda",      // pl_pl
        "Mod config could not be read",                  // en_us
    ];

    pub fn mod_dependency_problem() -> &'static str {
        pick(&TABLE_MOD_ITEMDEPENDENCY_PROBLEM, active())
    }

    pub fn mod_dependency_problem_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMDEPENDENCY_PROBLEM, lang)
    }

    static TABLE_MOD_ITEMDEPENDENCY_PROBLEM: [&str; Lang::COUNT] = [
        "模组依赖问题",                    // zh_cn
        "模組相依性問題",                  // zh_tw
        "MOD の依存関係の問題",            // ja_jp
        "모드 의존성 문제",                // ko_kr
        "Problem mit Mod-Abhängigkeiten",  // de_de
        "Problème de dépendance de mod",   // fr_fr
        "Problema de dependencia de mods", // es_es
        "Problema de dependência de mods", // pt_br
        "Проблема с зависимостями модов",  // ru_ru
        "Mod bağımlılığı sorunu",          // tr_tr
        "Problem z zależnościami modów",   // pl_pl
        "Mod dependency problem",          // en_us
    ];

    pub fn mod_failed_to_start() -> &'static str {
        pick(&TABLE_MOD_ITEMFAILED_TO_START, active())
    }

    pub fn mod_failed_to_start_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMFAILED_TO_START, lang)
    }

    static TABLE_MOD_ITEMFAILED_TO_START: [&str; Lang::COUNT] = [
        "模组启动失败",                      // zh_cn
        "模組啟動失敗",                      // zh_tw
        "MOD の起動に失敗しました",          // ja_jp
        "모드를 시작하지 못했습니다",        // ko_kr
        "Mod konnte nicht gestartet werden", // de_de
        "Échec du démarrage d'un mod",       // fr_fr
        "No se pudo iniciar el mod",         // es_es
        "Falha ao iniciar o mod",            // pt_br
        "Не удалось запустить мод",          // ru_ru
        "Mod başlatılamadı",                 // tr_tr
        "Nie udało się uruchomić moda",      // pl_pl
        "Mod failed to start",               // en_us
    ];

    pub fn mod_jar_was_extracted() -> &'static str {
        pick(&TABLE_MOD_ITEMJAR_WAS_EXTRACTED, active())
    }

    pub fn mod_jar_was_extracted_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMJAR_WAS_EXTRACTED, lang)
    }

    static TABLE_MOD_ITEMJAR_WAS_EXTRACTED: [&str; Lang::COUNT] = [
        "模组 jar 被解压",                  // zh_cn
        "模組 jar 被解壓縮",                // zh_tw
        "MOD の jar が展開されています",    // ja_jp
        "모드 jar가 압축 해제되었습니다",   // ko_kr
        "Mod-JAR wurde entpackt",           // de_de
        "Le JAR du mod a été extrait",      // fr_fr
        "Se ha extraído el JAR del mod",    // es_es
        "O JAR do mod foi extraído",        // pt_br
        "JAR мода был распакован",          // ru_ru
        "Mod JAR'ı çıkarılmış",             // tr_tr
        "Plik JAR moda został rozpakowany", // pl_pl
        "Mod jar was extracted",            // en_us
    ];

    pub fn mod_loading_problem() -> &'static str {
        pick(&TABLE_MOD_ITEMLOADING_PROBLEM, active())
    }

    pub fn mod_loading_problem_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMLOADING_PROBLEM, lang)
    }

    static TABLE_MOD_ITEMLOADING_PROBLEM: [&str; Lang::COUNT] = [
        "模组加载问题",                     // zh_cn
        "模組載入問題",                     // zh_tw
        "MOD の読み込みの問題",             // ja_jp
        "모드 로딩 문제",                   // ko_kr
        "Problem beim Laden von Mods",      // de_de
        "Problème de chargement de mod",    // fr_fr
        "Problema al cargar mods",          // es_es
        "Problema no carregamento de mods", // pt_br
        "Проблема загрузки модов",          // ru_ru
        "Mod yükleme sorunu",               // tr_tr
        "Problem z ładowaniem modów",       // pl_pl
        "Mod loading problem",              // en_us
    ];

    pub fn mod_needs_another_minecraft_version() -> &'static str {
        pick(&TABLE_MOD_ITEMNEEDS_ANOTHER_MINECRAFT_VERSION, active())
    }

    pub fn mod_needs_another_minecraft_version_in(lang: Lang) -> &'static str {
        pick(&TABLE_MOD_ITEMNEEDS_ANOTHER_MINECRAFT_VERSION, lang)
    }

    static TABLE_MOD_ITEMNEEDS_ANOTHER_MINECRAFT_VERSION: [&str; Lang::COUNT] = [
        "模组需要其他 Minecraft 版本",                     // zh_cn
        "模組需要其他 Minecraft 版本",                     // zh_tw
        "MOD には別の Minecraft バージョンが必要です",     // ja_jp
        "모드에 다른 Minecraft 버전이 필요합니다",         // ko_kr
        "Mod benötigt eine andere Minecraft-Version",      // de_de
        "Le mod nécessite une autre version de Minecraft", // fr_fr
        "El mod necesita otra versión de Minecraft",       // es_es
        "O mod precisa de outra versão do Minecraft",      // pt_br
        "Моду нужна другая версия Minecraft",              // ru_ru
        "Mod farklı bir Minecraft sürümü gerektiriyor",    // tr_tr
        "Mod wymaga innej wersji Minecrafta",              // pl_pl
        "Mod needs another Minecraft version",             // en_us
    ];

    pub fn neoforge_rejects_optifine() -> &'static str {
        pick(&TABLE_NEOFORGE_REJECTS_OPTIFINE, active())
    }

    pub fn neoforge_rejects_optifine_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEOFORGE_REJECTS_OPTIFINE, lang)
    }

    static TABLE_NEOFORGE_REJECTS_OPTIFINE: [&str; Lang::COUNT] = [
        "NeoForge 拒绝 OptiFine",            // zh_cn
        "NeoForge 拒絕 OptiFine",            // zh_tw
        "NeoForge は OptiFine を拒否します", // ja_jp
        "NeoForge가 OptiFine을 거부합니다",  // ko_kr
        "NeoForge lehnt OptiFine ab",        // de_de
        "NeoForge rejette OptiFine",         // fr_fr
        "NeoForge rechaza OptiFine",         // es_es
        "O NeoForge rejeita o OptiFine",     // pt_br
        "NeoForge отклоняет OptiFine",       // ru_ru
        "NeoForge, OptiFine'ı reddediyor",   // tr_tr
        "NeoForge odrzuca OptiFine",         // pl_pl
        "NeoForge rejects OptiFine",         // en_us
    ];

    pub fn night_config_error() -> &'static str {
        pick(&TABLE_NIGHT_CONFIG_ERROR, active())
    }

    pub fn night_config_error_in(lang: Lang) -> &'static str {
        pick(&TABLE_NIGHT_CONFIG_ERROR, lang)
    }

    static TABLE_NIGHT_CONFIG_ERROR: [&str; Lang::COUNT] = [
        "Night Config 错误",     // zh_cn
        "Night Config 錯誤",     // zh_tw
        "Night Config のエラー", // ja_jp
        "Night Config 오류",     // ko_kr
        "Night-Config-Fehler",   // de_de
        "Erreur Night Config",   // fr_fr
        "Error de Night Config", // es_es
        "Erro do Night Config",  // pt_br
        "Ошибка Night Config",   // ru_ru
        "Night Config hatası",   // tr_tr
        "Błąd Night Config",     // pl_pl
        "Night Config error",    // en_us
    ];

    pub fn opengl_is_not_supported() -> &'static str {
        pick(&TABLE_OPENGL_IS_NOT_SUPPORTED, active())
    }

    pub fn opengl_is_not_supported_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPENGL_IS_NOT_SUPPORTED, lang)
    }

    static TABLE_OPENGL_IS_NOT_SUPPORTED: [&str; Lang::COUNT] = [
        "不支持 OpenGL",                   // zh_cn
        "不支援 OpenGL",                   // zh_tw
        "OpenGL はサポートされていません", // ja_jp
        "OpenGL이 지원되지 않습니다",      // ko_kr
        "OpenGL wird nicht unterstützt",   // de_de
        "OpenGL n'est pas pris en charge", // fr_fr
        "OpenGL no es compatible",         // es_es
        "OpenGL não é compatível",         // pt_br
        "OpenGL не поддерживается",        // ru_ru
        "OpenGL desteklenmiyor",           // tr_tr
        "OpenGL nie jest obsługiwany",     // pl_pl
        "OpenGL is not supported",         // en_us
    ];

    pub fn opengl_operation_failed() -> &'static str {
        pick(&TABLE_OPENGL_OPERATION_FAILED, active())
    }

    pub fn opengl_operation_failed_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPENGL_OPERATION_FAILED, lang)
    }

    static TABLE_OPENGL_OPERATION_FAILED: [&str; Lang::COUNT] = [
        "OpenGL 操作失败",                  // zh_cn
        "OpenGL 操作失敗",                  // zh_tw
        "OpenGL 操作に失敗しました",        // ja_jp
        "OpenGL 작업이 실패했습니다",       // ko_kr
        "OpenGL-Vorgang fehlgeschlagen",    // de_de
        "Échec d'une opération OpenGL",     // fr_fr
        "Error en una operación de OpenGL", // es_es
        "Falha em uma operação do OpenGL",  // pt_br
        "Ошибка операции OpenGL",           // ru_ru
        "OpenGL işlemi başarısız",          // tr_tr
        "Operacja OpenGL nie powiodła się", // pl_pl
        "OpenGL operation failed",          // en_us
    ];

    pub fn opengl_window_failed_to_start() -> &'static str {
        pick(&TABLE_OPENGL_WINDOW_FAILED_TO_START, active())
    }

    pub fn opengl_window_failed_to_start_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPENGL_WINDOW_FAILED_TO_START, lang)
    }

    static TABLE_OPENGL_WINDOW_FAILED_TO_START: [&str; Lang::COUNT] = [
        "OpenGL 窗口启动失败",                          // zh_cn
        "OpenGL 視窗啟動失敗",                          // zh_tw
        "OpenGL ウィンドウの起動に失敗しました",        // ja_jp
        "OpenGL 창을 시작하지 못했습니다",              // ko_kr
        "OpenGL-Fenster konnte nicht gestartet werden", // de_de
        "Échec du démarrage de la fenêtre OpenGL",      // fr_fr
        "No se pudo iniciar la ventana de OpenGL",      // es_es
        "Não foi possível iniciar a janela do OpenGL",  // pt_br
        "Не удалось запустить окно OpenGL",             // ru_ru
        "OpenGL penceresi başlatılamadı",               // tr_tr
        "Nie udało się uruchomić okna OpenGL",          // pl_pl
        "OpenGL window failed to start",                // en_us
    ];

    pub fn openj9_is_not_supported() -> &'static str {
        pick(&TABLE_OPENJ9_IS_NOT_SUPPORTED, active())
    }

    pub fn openj9_is_not_supported_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPENJ9_IS_NOT_SUPPORTED, lang)
    }

    static TABLE_OPENJ9_IS_NOT_SUPPORTED: [&str; Lang::COUNT] = [
        "不支持 OpenJ9",                   // zh_cn
        "不支援 OpenJ9",                   // zh_tw
        "OpenJ9 はサポートされていません", // ja_jp
        "OpenJ9은(는) 지원되지 않습니다",  // ko_kr
        "OpenJ9 wird nicht unterstützt",   // de_de
        "OpenJ9 n'est pas pris en charge", // fr_fr
        "OpenJ9 no es compatible",         // es_es
        "OpenJ9 não é compatível",         // pt_br
        "OpenJ9 не поддерживается",        // ru_ru
        "OpenJ9 desteklenmiyor",           // tr_tr
        "OpenJ9 nie jest obsługiwany",     // pl_pl
        "OpenJ9 is not supported",         // en_us
    ];

    pub fn optifine_installed_twice() -> &'static str {
        pick(&TABLE_OPTIFINE_INSTALLED_TWICE, active())
    }

    pub fn optifine_installed_twice_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPTIFINE_INSTALLED_TWICE, lang)
    }

    static TABLE_OPTIFINE_INSTALLED_TWICE: [&str; Lang::COUNT] = [
        "重复安装 OptiFine",                         // zh_cn
        "重複安裝 OptiFine",                         // zh_tw
        "OptiFine が二重にインストールされています", // ja_jp
        "OptiFine이 두 번 설치되었습니다",           // ko_kr
        "OptiFine ist doppelt installiert",          // de_de
        "OptiFine est installé deux fois",           // fr_fr
        "OptiFine está instalado dos veces",         // es_es
        "O OptiFine está instalado duas vezes",      // pt_br
        "OptiFine установлен дважды",                // ru_ru
        "OptiFine iki kez kurulmuş",                 // tr_tr
        "OptiFine jest zainstalowany dwukrotnie",    // pl_pl
        "OptiFine installed twice",                  // en_us
    ];

    pub fn optifine_is_incompatible_with_forge() -> &'static str {
        pick(&TABLE_OPTIFINE_IS_INCOMPATIBLE_WITH_FORGE, active())
    }

    pub fn optifine_is_incompatible_with_forge_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPTIFINE_IS_INCOMPATIBLE_WITH_FORGE, lang)
    }

    static TABLE_OPTIFINE_IS_INCOMPATIBLE_WITH_FORGE: [&str; Lang::COUNT] = [
        "OptiFine 与 Forge 不兼容",                // zh_cn
        "OptiFine 與 Forge 不相容",                // zh_tw
        "OptiFine は Forge と互換性がありません",  // ja_jp
        "OptiFine이 Forge와 호환되지 않습니다",    // ko_kr
        "OptiFine ist nicht mit Forge kompatibel", // de_de
        "OptiFine est incompatible avec Forge",    // fr_fr
        "OptiFine no es compatible con Forge",     // es_es
        "OptiFine é incompatível com o Forge",     // pt_br
        "OptiFine несовместим с Forge",            // ru_ru
        "OptiFine, Forge ile uyumlu değil",        // tr_tr
        "OptiFine jest niezgodny z Forge",         // pl_pl
        "OptiFine is incompatible with Forge",     // en_us
    ];

    pub fn optifine_prevents_world_loading() -> &'static str {
        pick(&TABLE_OPTIFINE_PREVENTS_WORLD_LOADING, active())
    }

    pub fn optifine_prevents_world_loading_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPTIFINE_PREVENTS_WORLD_LOADING, lang)
    }

    static TABLE_OPTIFINE_PREVENTS_WORLD_LOADING: [&str; Lang::COUNT] = [
        "OptiFine 导致世界无法加载",                   // zh_cn
        "OptiFine 導致世界無法載入",                   // zh_tw
        "OptiFine がワールドの読み込みを妨げています", // ja_jp
        "OptiFine이 월드 로드를 방해합니다",           // ko_kr
        "OptiFine verhindert das Laden der Welt",      // de_de
        "OptiFine empêche le chargement du monde",     // fr_fr
        "OptiFine impide cargar el mundo",             // es_es
        "OptiFine impede o carregamento do mundo",     // pt_br
        "OptiFine мешает загрузке мира",               // ru_ru
        "OptiFine dünyanın yüklenmesini engelliyor",   // tr_tr
        "OptiFine uniemożliwia wczytanie świata",      // pl_pl
        "OptiFine prevents world loading",             // en_us
    ];

    pub fn out_of_memory() -> &'static str {
        pick(&TABLE_OUT_OF_MEMORY, active())
    }

    pub fn out_of_memory_in(lang: Lang) -> &'static str {
        pick(&TABLE_OUT_OF_MEMORY, lang)
    }

    static TABLE_OUT_OF_MEMORY: [&str; Lang::COUNT] = [
        "内存不足",                       // zh_cn
        "記憶體不足",                     // zh_tw
        "メモリ不足",                     // ja_jp
        "메모리 부족",                    // ko_kr
        "Nicht genügend Arbeitsspeicher", // de_de
        "Mémoire insuffisante",           // fr_fr
        "Memoria insuficiente",           // es_es
        "Memória insuficiente",           // pt_br
        "Недостаточно памяти",            // ru_ru
        "Bellek yetersiz",                // tr_tr
        "Brak pamięci",                   // pl_pl
        "Out of memory",                  // en_us
    ];

    pub fn performant_conflicts_with_optifine() -> &'static str {
        pick(&TABLE_PERFORMANT_CONFLICTS_WITH_OPTIFINE, active())
    }

    pub fn performant_conflicts_with_optifine_in(lang: Lang) -> &'static str {
        pick(&TABLE_PERFORMANT_CONFLICTS_WITH_OPTIFINE, lang)
    }

    static TABLE_PERFORMANT_CONFLICTS_WITH_OPTIFINE: [&str; Lang::COUNT] = [
        "Performant 与 OptiFine 冲突",                // zh_cn
        "Performant 與 OptiFine 衝突",                // zh_tw
        "Performant が OptiFine と競合します",        // ja_jp
        "Performant가 OptiFine과 충돌합니다",         // ko_kr
        "Performant steht im Konflikt mit OptiFine",  // de_de
        "Performant entre en conflit avec OptiFine",  // fr_fr
        "Performant entra en conflicto con OptiFine", // es_es
        "Performant entra em conflito com OptiFine",  // pt_br
        "Performant конфликтует с OptiFine",          // ru_ru
        "Performant, OptiFine ile çakışıyor",         // tr_tr
        "Performant koliduje z OptiFine",             // pl_pl
        "Performant conflicts with OptiFine",         // en_us
    ];

    pub fn rtss_conflicts_with_sodium() -> &'static str {
        pick(&TABLE_RTSS_CONFLICTS_WITH_SODIUM, active())
    }

    pub fn rtss_conflicts_with_sodium_in(lang: Lang) -> &'static str {
        pick(&TABLE_RTSS_CONFLICTS_WITH_SODIUM, lang)
    }

    static TABLE_RTSS_CONFLICTS_WITH_SODIUM: [&str; Lang::COUNT] = [
        "RTSS 与 Sodium 冲突",                // zh_cn
        "RTSS 與 Sodium 衝突",                // zh_tw
        "RTSS が Sodium と競合します",        // ja_jp
        "RTSS가 Sodium과 충돌합니다",         // ko_kr
        "RTSS steht im Konflikt mit Sodium",  // de_de
        "RTSS entre en conflit avec Sodium",  // fr_fr
        "RTSS entra en conflicto con Sodium", // es_es
        "RTSS entra em conflito com Sodium",  // pt_br
        "RTSS конфликтует с Sodium",          // ru_ru
        "RTSS, Sodium ile çakışıyor",         // tr_tr
        "RTSS koliduje z Sodium",             // pl_pl
        "RTSS conflicts with Sodium",         // en_us
    ];

    pub fn shaders_mod_conflicts_with_optifine() -> &'static str {
        pick(&TABLE_SHADERS_MOD_CONFLICTS_WITH_OPTIFINE, active())
    }

    pub fn shaders_mod_conflicts_with_optifine_in(lang: Lang) -> &'static str {
        pick(&TABLE_SHADERS_MOD_CONFLICTS_WITH_OPTIFINE, lang)
    }

    static TABLE_SHADERS_MOD_CONFLICTS_WITH_OPTIFINE: [&str; Lang::COUNT] = [
        "Shaders Mod 与 OptiFine 冲突",                // zh_cn
        "Shaders Mod 與 OptiFine 衝突",                // zh_tw
        "Shaders Mod が OptiFine と競合します",        // ja_jp
        "Shaders Mod가 OptiFine과 충돌합니다",         // ko_kr
        "Shaders Mod steht im Konflikt mit OptiFine",  // de_de
        "Shaders Mod entre en conflit avec OptiFine",  // fr_fr
        "Shaders Mod entra en conflicto con OptiFine", // es_es
        "Shaders Mod entra em conflito com OptiFine",  // pt_br
        "Shaders Mod конфликтует с OptiFine",          // ru_ru
        "Shaders Mod, OptiFine ile çakışıyor",         // tr_tr
        "Shaders Mod koliduje z OptiFine",             // pl_pl
        "Shaders Mod conflicts with OptiFine",         // en_us
    ];

    pub fn texture_pack_resolution_too_high() -> &'static str {
        pick(&TABLE_TEXTURE_PACK_RESOLUTION_TOO_HIGH, active())
    }

    pub fn texture_pack_resolution_too_high_in(lang: Lang) -> &'static str {
        pick(&TABLE_TEXTURE_PACK_RESOLUTION_TOO_HIGH, lang)
    }

    static TABLE_TEXTURE_PACK_RESOLUTION_TOO_HIGH: [&str; Lang::COUNT] = [
        "材质包分辨率过高",                                  // zh_cn
        "材質包解析度過高",                                  // zh_tw
        "テクスチャパックの解像度が高すぎます",              // ja_jp
        "텍스처 팩 해상도가 너무 높습니다",                  // ko_kr
        "Auflösung des Texturpakets zu hoch",                // de_de
        "Résolution du pack de textures trop élevée",        // fr_fr
        "Resolución del paquete de texturas demasiado alta", // es_es
        "Resolução do pacote de texturas muito alta",        // pt_br
        "Слишком высокое разрешение набора текстур",         // ru_ru
        "Doku paketi çözünürlüğü çok yüksek",                // tr_tr
        "Zbyt wysoka rozdzielczość paczki tekstur",          // pl_pl
        "Texture pack resolution too high",                  // en_us
    ];

    pub fn too_many_mods_id_limit() -> &'static str {
        pick(&TABLE_TOO_MANY_MODS_ID_LIMIT, active())
    }

    pub fn too_many_mods_id_limit_in(lang: Lang) -> &'static str {
        pick(&TABLE_TOO_MANY_MODS_ID_LIMIT, lang)
    }

    static TABLE_TOO_MANY_MODS_ID_LIMIT: [&str; Lang::COUNT] = [
        "模组过多（ID 上限）",            // zh_cn
        "模組過多（ID 上限）",            // zh_tw
        "MOD が多すぎます（ID 上限）",    // ja_jp
        "모드가 너무 많습니다(ID 한도)",  // ko_kr
        "Zu viele Mods (ID-Limit)",       // de_de
        "Trop de mods (limite d'ID)",     // fr_fr
        "Demasiados mods (límite de ID)", // es_es
        "Mods demais (limite de ID)",     // pt_br
        "Слишком много модов (лимит ID)", // ru_ru
        "Çok fazla mod (ID sınırı)",      // tr_tr
        "Zbyt wiele modów (limit ID)",    // pl_pl
        "Too many mods (ID limit)",       // en_us
    ];

    pub fn twilight_forest_conflicts_with_optifine() -> &'static str {
        pick(&TABLE_TWILIGHT_FOREST_CONFLICTS_WITH_OPTIFINE, active())
    }

    pub fn twilight_forest_conflicts_with_optifine_in(lang: Lang) -> &'static str {
        pick(&TABLE_TWILIGHT_FOREST_CONFLICTS_WITH_OPTIFINE, lang)
    }

    static TABLE_TWILIGHT_FOREST_CONFLICTS_WITH_OPTIFINE: [&str; Lang::COUNT] = [
        "Twilight Forest 与 OptiFine 冲突",                // zh_cn
        "Twilight Forest 與 OptiFine 衝突",                // zh_tw
        "Twilight Forest が OptiFine と競合します",        // ja_jp
        "Twilight Forest가 OptiFine과 충돌합니다",         // ko_kr
        "Twilight Forest steht im Konflikt mit OptiFine",  // de_de
        "Twilight Forest entre en conflit avec OptiFine",  // fr_fr
        "Twilight Forest entra en conflicto con OptiFine", // es_es
        "Twilight Forest entra em conflito com OptiFine",  // pt_br
        "Twilight Forest конфликтует с OptiFine",          // ru_ru
        "Twilight Forest, OptiFine ile çakışıyor",         // tr_tr
        "Twilight Forest koliduje z OptiFine",             // pl_pl
        "Twilight Forest conflicts with OptiFine",         // en_us
    ];

    pub fn application_error() -> &'static str {
        pick(&TABLE_APPLICATION_ERROR, active())
    }

    pub fn application_error_in(lang: Lang) -> &'static str {
        pick(&TABLE_APPLICATION_ERROR, lang)
    }

    static TABLE_APPLICATION_ERROR: [&str; Lang::COUNT] = [
        "应用程序错误",           // zh_cn
        "應用程式錯誤",           // zh_tw
        "アプリケーションエラー", // ja_jp
        "애플리케이션 오류",      // ko_kr
        "Anwendungsfehler",       // de_de
        "Erreur d'application",   // fr_fr
        "Error de la aplicación", // es_es
        "Erro do aplicativo",     // pt_br
        "Ошибка приложения",      // ru_ru
        "Uygulama hatası",        // tr_tr
        "Błąd aplikacji",         // pl_pl
        "application error",      // en_us
    ];

    pub fn interrupted() -> &'static str {
        pick(&TABLE_INTERRUPTED, active())
    }

    pub fn interrupted_in(lang: Lang) -> &'static str {
        pick(&TABLE_INTERRUPTED, lang)
    }

    static TABLE_INTERRUPTED: [&str; Lang::COUNT] = [
        "已中断",         // zh_cn
        "已中斷",         // zh_tw
        "中断されました", // ja_jp
        "중단됨",         // ko_kr
        "Unterbrochen",   // de_de
        "Interrompu",     // fr_fr
        "Interrumpido",   // es_es
        "Interrompido",   // pt_br
        "Прервано",       // ru_ru
        "Kesildi",        // tr_tr
        "Przerwano",      // pl_pl
        "interrupted",    // en_us
    ];

    pub fn killed_by_the_system() -> &'static str {
        pick(&TABLE_KILLED_BY_THE_SYSTEM, active())
    }

    pub fn killed_by_the_system_in(lang: Lang) -> &'static str {
        pick(&TABLE_KILLED_BY_THE_SYSTEM, lang)
    }

    static TABLE_KILLED_BY_THE_SYSTEM: [&str; Lang::COUNT] = [
        "被系统终止",                         // zh_cn
        "被系統終止",                         // zh_tw
        "システムによって強制終了されました", // ja_jp
        "시스템에 의해 종료됨",               // ko_kr
        "Vom System beendet",                 // de_de
        "Arrêté par le système",              // fr_fr
        "Terminado por el sistema",           // es_es
        "Encerrado pelo sistema",             // pt_br
        "Завершено системой",                 // ru_ru
        "Sistem tarafından sonlandırıldı",    // tr_tr
        "Zakończony przez system",            // pl_pl
        "killed by the system",               // en_us
    ];

    pub fn macos_java_incompatibility() -> &'static str {
        pick(&TABLE_MACOS_JAVA_INCOMPATIBILITY, active())
    }

    pub fn macos_java_incompatibility_in(lang: Lang) -> &'static str {
        pick(&TABLE_MACOS_JAVA_INCOMPATIBILITY, lang)
    }

    static TABLE_MACOS_JAVA_INCOMPATIBILITY: [&str; Lang::COUNT] = [
        "macOS Java 兼容性问题",                // zh_cn
        "macOS Java 相容性問題",                // zh_tw
        "macOS と Java の互換性の問題",         // ja_jp
        "macOS와 Java 호환성 문제",             // ko_kr
        "Java-Inkompatibilität unter macOS",    // de_de
        "Incompatibilité entre macOS et Java",  // fr_fr
        "Incompatibilidad entre macOS y Java",  // es_es
        "Incompatibilidade entre macOS e Java", // pt_br
        "Несовместимость Java с macOS",         // ru_ru
        "macOS ve Java uyumsuzluğu",            // tr_tr
        "Niezgodność Javy z macOS",             // pl_pl
        "macOS Java incompatibility",           // en_us
    ];

    pub fn normal_exit() -> &'static str {
        pick(&TABLE_NORMAL_EXIT, active())
    }

    pub fn normal_exit_in(lang: Lang) -> &'static str {
        pick(&TABLE_NORMAL_EXIT, lang)
    }

    static TABLE_NORMAL_EXIT: [&str; Lang::COUNT] = [
        "正常退出",             // zh_cn
        "正常結束",             // zh_tw
        "正常終了",             // ja_jp
        "정상 종료",            // ko_kr
        "Normal beendet",       // de_de
        "Sortie normale",       // fr_fr
        "Salida normal",        // es_es
        "Saída normal",         // pt_br
        "Нормальный выход",     // ru_ru
        "Normal çıkış",         // tr_tr
        "Normalne zakończenie", // pl_pl
        "normal exit",          // en_us
    ];
}

/// CrashView strings.
pub mod crash_view {
    use super::super::{Lang, active, pick};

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

    pub fn crash_report() -> &'static str {
        pick(&TABLE_CRASH_REPORT, active())
    }

    pub fn crash_report_in(lang: Lang) -> &'static str {
        pick(&TABLE_CRASH_REPORT, lang)
    }

    static TABLE_CRASH_REPORT: [&str; Lang::COUNT] = [
        "崩溃报告",            // zh_cn
        "崩潰報告",            // zh_tw
        "クラッシュレポート",  // ja_jp
        "충돌 보고서",         // ko_kr
        "Absturzbericht",      // de_de
        "Rapport de plantage", // fr_fr
        "Informe de bloqueo",  // es_es
        "Relatório de falha",  // pt_br
        "Отчёт о сбое",        // ru_ru
        "Çökme raporu",        // tr_tr
        "Raport o awarii",     // pl_pl
        "Crash report",        // en_us
    ];

    pub fn suspicious_keywords() -> &'static str {
        pick(&TABLE_SUSPICIOUS_KEYWORDS, active())
    }

    pub fn suspicious_keywords_in(lang: Lang) -> &'static str {
        pick(&TABLE_SUSPICIOUS_KEYWORDS, lang)
    }

    static TABLE_SUSPICIOUS_KEYWORDS: [&str; Lang::COUNT] = [
        "可疑的关键词：",                 // zh_cn
        "可疑的關鍵字：",                 // zh_tw
        "疑わしいキーワード：",           // ja_jp
        "의심되는 키워드:",               // ko_kr
        "Verdächtige Schlüsselwörter:",   // de_de
        "Mots-clés suspects :",           // fr_fr
        "Palabras clave sospechosas:",    // es_es
        "Palavras-chave suspeitas:",      // pt_br
        "Подозрительные ключевые слова:", // ru_ru
        "Şüpheli anahtar kelimeler:",     // tr_tr
        "Podejrzane słowa kluczowe:",     // pl_pl
        "Suspicious keywords:",           // en_us
    ];
}
