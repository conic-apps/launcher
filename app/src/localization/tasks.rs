// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The task descriptions the footer and the notification centre show

/// TaskText strings.
pub mod task_text {
    use super::super::{Lang, active, pick};

    pub fn copying_files() -> &'static str {
        pick(&TABLE_COPYING_FILES, active())
    }

    pub fn copying_files_in(lang: Lang) -> &'static str {
        pick(&TABLE_COPYING_FILES, lang)
    }

    static TABLE_COPYING_FILES: [&str; Lang::COUNT] = [
        "正在复制文件",           // zh_cn
        "正在複製檔案",           // zh_tw
        "ファイルをコピー中",     // ja_jp
        "파일 복사 중",           // ko_kr
        "Dateien werden kopiert", // de_de
        "Copie des fichiers",     // fr_fr
        "Copiando archivos",      // es_es
        "Copiando arquivos",      // pt_br
        "Копирование файлов",     // ru_ru
        "Dosyalar kopyalanıyor",  // tr_tr
        "Kopiowanie plików",      // pl_pl
        "Copying files",          // en_us
    ];

    pub fn downloading() -> &'static str {
        pick(&TABLE_DOWNLOADING, active())
    }

    pub fn downloading_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING, lang)
    }

    static TABLE_DOWNLOADING: [&str; Lang::COUNT] = [
        "下载中",               // zh_cn
        "下載中",               // zh_tw
        "ダウンロード中",       // ja_jp
        "다운로드 중",          // ko_kr
        "Wird heruntergeladen", // de_de
        "Téléchargement",       // fr_fr
        "Descargando",          // es_es
        "Baixando",             // pt_br
        "Загрузка",             // ru_ru
        "İndiriliyor",          // tr_tr
        "Pobieranie",           // pl_pl
        "Downloading",          // en_us
    ];

    pub fn downloading_conic_nexus() -> &'static str {
        pick(&TABLE_DOWNLOADING_CONIC_NEXUS, active())
    }

    pub fn downloading_conic_nexus_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_CONIC_NEXUS, lang)
    }

    static TABLE_DOWNLOADING_CONIC_NEXUS: [&str; Lang::COUNT] = [
        "正在下载 Conic Nexus",             // zh_cn
        "正在下載 Conic Nexus",             // zh_tw
        "Conic Nexus をダウンロード中",     // ja_jp
        "Conic Nexus 다운로드 중",          // ko_kr
        "Conic Nexus wird heruntergeladen", // de_de
        "Téléchargement de Conic Nexus",    // fr_fr
        "Descargando Conic Nexus",          // es_es
        "Baixando o Conic Nexus",           // pt_br
        "Загрузка Conic Nexus",             // ru_ru
        "Conic Nexus indiriliyor",          // tr_tr
        "Pobieranie Conic Nexus",           // pl_pl
        "Downloading Conic Nexus",          // en_us
    ];

    pub fn downloading_subject() -> &'static str {
        pick(&TABLE_DOWNLOADING_SUBJECT, active())
    }

    pub fn downloading_subject_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_SUBJECT, lang)
    }

    static TABLE_DOWNLOADING_SUBJECT: [&str; Lang::COUNT] = [
        "正在下载 {}",             // zh_cn
        "正在下載 {}",             // zh_tw
        "{} をダウンロード中",     // ja_jp
        "{} 다운로드 중",          // ko_kr
        "{} wird heruntergeladen", // de_de
        "Téléchargement de {}",    // fr_fr
        "Descargando {}",          // es_es
        "Baixando {}",             // pt_br
        "Загрузка {}",             // ru_ru
        "{} indiriliyor",          // tr_tr
        "Pobieranie {}",           // pl_pl
        "Downloading {}",          // en_us
    ];

    pub fn extracting_files() -> &'static str {
        pick(&TABLE_EXTRACTING_FILES, active())
    }

    pub fn extracting_files_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXTRACTING_FILES, lang)
    }

    static TABLE_EXTRACTING_FILES: [&str; Lang::COUNT] = [
        "解压文件",                // zh_cn
        "解壓縮檔案",              // zh_tw
        "ファイルを展開中",        // ja_jp
        "파일 압축 해제 중",       // ko_kr
        "Dateien werden entpackt", // de_de
        "Extraction des fichiers", // fr_fr
        "Extrayendo archivos",     // es_es
        "Extraindo arquivos",      // pt_br
        "Распаковка файлов",       // ru_ru
        "Dosyalar çıkarılıyor",    // tr_tr
        "Wypakowywanie plików",    // pl_pl
        "Extracting files",        // en_us
    ];

    pub fn finishing() -> &'static str {
        pick(&TABLE_FINISHING, active())
    }

    pub fn finishing_in(lang: Lang) -> &'static str {
        pick(&TABLE_FINISHING, lang)
    }

    static TABLE_FINISHING: [&str; Lang::COUNT] = [
        "即将完成",           // zh_cn
        "即將完成",           // zh_tw
        "まもなく完了",       // ja_jp
        "마무리 중",          // ko_kr
        "Wird abgeschlossen", // de_de
        "Finalisation",       // fr_fr
        "Finalizando",        // es_es
        "Finalizando",        // pt_br
        "Завершение",         // ru_ru
        "Tamamlanıyor",       // tr_tr
        "Kończenie",          // pl_pl
        "Finishing",          // en_us
    ];

    pub fn importing_subject() -> &'static str {
        pick(&TABLE_IMPORTING_SUBJECT, active())
    }

    pub fn importing_subject_in(lang: Lang) -> &'static str {
        pick(&TABLE_IMPORTING_SUBJECT, lang)
    }

    static TABLE_IMPORTING_SUBJECT: [&str; Lang::COUNT] = [
        "正在导入 {}",        // zh_cn
        "正在匯入 {}",        // zh_tw
        "{} をインポート中",  // ja_jp
        "{} 가져오는 중",     // ko_kr
        "{} wird importiert", // de_de
        "Importation de {}",  // fr_fr
        "Importando {}",      // es_es
        "Importando {}",      // pt_br
        "Импорт {}",          // ru_ru
        "{} içe aktarılıyor", // tr_tr
        "Importowanie {}",    // pl_pl
        "Importing {}",       // en_us
    ];

    pub fn installing_java() -> &'static str {
        pick(&TABLE_INSTALLING_JAVA, active())
    }

    pub fn installing_java_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALLING_JAVA, lang)
    }

    static TABLE_INSTALLING_JAVA: [&str; Lang::COUNT] = [
        "安装 Java",             // zh_cn
        "安裝 Java",             // zh_tw
        "Java をインストール中", // ja_jp
        "Java 설치 중",          // ko_kr
        "Java wird installiert", // de_de
        "Installation de Java",  // fr_fr
        "Instalando Java",       // es_es
        "Instalando o Java",     // pt_br
        "Установка Java",        // ru_ru
        "Java kuruluyor",        // tr_tr
        "Instalowanie Java",     // pl_pl
        "Installing Java",       // en_us
    ];

    pub fn installing_game() -> &'static str {
        pick(&TABLE_INSTALLING_GAME, active())
    }

    pub fn installing_game_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALLING_GAME, lang)
    }

    static TABLE_INSTALLING_GAME: [&str; Lang::COUNT] = [
        "安装游戏",               // zh_cn
        "安裝遊戲",               // zh_tw
        "ゲームをインストール中", // ja_jp
        "게임 설치 중",           // ko_kr
        "Spiel wird installiert", // de_de
        "Installation du jeu",    // fr_fr
        "Instalando el juego",    // es_es
        "Instalando o jogo",      // pt_br
        "Установка игры",         // ru_ru
        "Oyun kuruluyor",         // tr_tr
        "Instalowanie gry",       // pl_pl
        "Installing game",        // en_us
    ];

    pub fn installing_mod_loader() -> &'static str {
        pick(&TABLE_INSTALLING_MOD_LOADER, active())
    }

    pub fn installing_mod_loader_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALLING_MOD_LOADER, lang)
    }

    static TABLE_INSTALLING_MOD_LOADER: [&str; Lang::COUNT] = [
        "安装模组加载器",                   // zh_cn
        "安裝模組載入器",                   // zh_tw
        "MODローダーをインストール中",      // ja_jp
        "모드 로더 설치 중",                // ko_kr
        "Mod-Loader wird installiert",      // de_de
        "Installation du chargeur de mods", // fr_fr
        "Instalando el cargador de mods",   // es_es
        "Instalando o carregador de mods",  // pt_br
        "Установка загрузчика модов",       // ru_ru
        "Mod yükleyici kuruluyor",          // tr_tr
        "Instalowanie loadera modów",       // pl_pl
        "Installing mod loader",            // en_us
    ];

    pub fn installing_subject() -> &'static str {
        pick(&TABLE_INSTALLING_SUBJECT, active())
    }

    pub fn installing_subject_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTALLING_SUBJECT, lang)
    }

    static TABLE_INSTALLING_SUBJECT: [&str; Lang::COUNT] = [
        "正在安装 {}",         // zh_cn
        "正在安裝 {}",         // zh_tw
        "{} をインストール中", // ja_jp
        "{} 설치 중",          // ko_kr
        "{} wird installiert", // de_de
        "Installation de {}",  // fr_fr
        "Instalando {}",       // es_es
        "Instalando {}",       // pt_br
        "Установка {}",        // ru_ru
        "{} kuruluyor",        // tr_tr
        "Instalowanie {}",     // pl_pl
        "Installing {}",       // en_us
    ];

    pub fn preparing() -> &'static str {
        pick(&TABLE_PREPARING, active())
    }

    pub fn preparing_in(lang: Lang) -> &'static str {
        pick(&TABLE_PREPARING, lang)
    }

    static TABLE_PREPARING: [&str; Lang::COUNT] = [
        "准备中",           // zh_cn
        "準備中",           // zh_tw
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

    pub fn stopping() -> &'static str {
        pick(&TABLE_STOPPING, active())
    }

    pub fn stopping_in(lang: Lang) -> &'static str {
        pick(&TABLE_STOPPING, lang)
    }

    static TABLE_STOPPING: [&str; Lang::COUNT] = [
        "正在停止…",       // zh_cn
        "正在停止…",       // zh_tw
        "停止しています…", // ja_jp
        "중지 중…",        // ko_kr
        "Wird beendet…",   // de_de
        "Arrêt…",          // fr_fr
        "Deteniendo…",     // es_es
        "Parando…",        // pt_br
        "Остановка…",      // ru_ru
        "Durduruluyor…",   // tr_tr
        "Zatrzymywanie…",  // pl_pl
        "Stopping…",       // en_us
    ];

    pub fn verifying_files() -> &'static str {
        pick(&TABLE_VERIFYING_FILES, active())
    }

    pub fn verifying_files_in(lang: Lang) -> &'static str {
        pick(&TABLE_VERIFYING_FILES, lang)
    }

    static TABLE_VERIFYING_FILES: [&str; Lang::COUNT] = [
        "校验文件",                  // zh_cn
        "驗證檔案",                  // zh_tw
        "ファイルを検証中",          // ja_jp
        "파일 확인 중",              // ko_kr
        "Dateien werden geprüft",    // de_de
        "Vérification des fichiers", // fr_fr
        "Verificando archivos",      // es_es
        "Verificando arquivos",      // pt_br
        "Проверка файлов",           // ru_ru
        "Dosyalar doğrulanıyor",     // tr_tr
        "Sprawdzanie plików",        // pl_pl
        "Verifying files",           // en_us
    ];

    pub fn waiting_for_other_tasks_to_finish() -> &'static str {
        pick(&TABLE_WAITING_FOR_OTHER_TASKS_TO_FINISH, active())
    }

    pub fn waiting_for_other_tasks_to_finish_in(lang: Lang) -> &'static str {
        pick(&TABLE_WAITING_FOR_OTHER_TASKS_TO_FINISH, lang)
    }

    static TABLE_WAITING_FOR_OTHER_TASKS_TO_FINISH: [&str; Lang::COUNT] = [
        "等待其他任务完成",                        // zh_cn
        "等待其他任務完成",                        // zh_tw
        "他のタスクの完了を待っています",          // ja_jp
        "다른 작업이 완료되기를 기다리는 중",      // ko_kr
        "Wartet auf andere Aufgaben",              // de_de
        "En attente d'autres tâches",              // fr_fr
        "Esperando a que terminen otras tareas",   // es_es
        "Aguardando outras tarefas",               // pt_br
        "Ожидание завершения других задач",        // ru_ru
        "Diğer görevlerin bitmesi bekleniyor",     // tr_tr
        "Oczekiwanie na zakończenie innych zadań", // pl_pl
        "Waiting for other tasks to finish",       // en_us
    ];
}
