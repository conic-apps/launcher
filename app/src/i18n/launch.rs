// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The launch screen and its dialogs

/// LaunchDialogs strings.
pub mod launch_dialogs {
    use super::super::{Lang, active, pick};

    pub fn cancel_launch() -> &'static str {
        pick(&TABLE_CANCEL_LAUNCH, active())
    }

    pub fn cancel_launch_in(lang: Lang) -> &'static str {
        pick(&TABLE_CANCEL_LAUNCH, lang)
    }

    static TABLE_CANCEL_LAUNCH: [&str; Lang::COUNT] = [
        "取消启动",             // zh_cn
        "取消啟動",             // zh_tw
        "起動をキャンセル",     // ja_jp
        "실행 취소",            // ko_kr
        "Start abbrechen",      // de_de
        "Annuler le lancement", // fr_fr
        "Cancelar el inicio",   // es_es
        "Cancelar início",      // pt_br
        "Отменить запуск",      // ru_ru
        "Başlatmayı iptal et",  // tr_tr
        "Anuluj uruchamianie",  // pl_pl
        "Cancel launch",        // en_us
    ];

    pub fn could_not_find_a_suitable_java_runtime() -> &'static str {
        pick(&TABLE_COULD_NOT_FIND_A_SUITABLE_JAVA_RUNTIME, active())
    }

    pub fn could_not_find_a_suitable_java_runtime_in(lang: Lang) -> &'static str {
        pick(&TABLE_COULD_NOT_FIND_A_SUITABLE_JAVA_RUNTIME, lang)
    }

    static TABLE_COULD_NOT_FIND_A_SUITABLE_JAVA_RUNTIME: [&str; Lang::COUNT] = [
        "无法找到最合适的 Java 运行环境",               // zh_cn
        "無法找到最合適的 Java 執行環境",               // zh_tw
        "適切な Java ランタイムが見つかりませんでした", // ja_jp
        "적절한 Java 런타임을 찾을 수 없습니다",        // ko_kr
        "Es konnte keine passende Java-Laufzeitumgebung gefunden werden", // de_de
        "Aucune version de Java adaptée n'a été trouvée", // fr_fr
        "No se pudo encontrar un entorno de Java adecuado", // es_es
        "Não foi encontrado um ambiente Java adequado", // pt_br
        "Подходящая среда Java не найдена",             // ru_ru
        "Uygun bir Java çalışma zamanı bulunamadı",     // tr_tr
        "Nie znaleziono odpowiedniego środowiska uruchomieniowego Javy", // pl_pl
        "Could not find a suitable Java runtime",       // en_us
    ];

    pub fn failed_to_refresh_the_account_check_your_network_connection_and_try_again_or_log_in_to_the_account_again()
    -> &'static str {
        pick(&TABLE_FAILED_TO_REFRESH_THE_ACCOUNT_CHECK_YOUR_NETWORK_CONNECTION_AND_TRY_AGAIN_OR_LOG_IN_TO_THE_ACCOUNT_AGAIN, active())
    }

    pub fn failed_to_refresh_the_account_check_your_network_connection_and_try_again_or_log_in_to_the_account_again_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_FAILED_TO_REFRESH_THE_ACCOUNT_CHECK_YOUR_NETWORK_CONNECTION_AND_TRY_AGAIN_OR_LOG_IN_TO_THE_ACCOUNT_AGAIN, lang)
    }

    static TABLE_FAILED_TO_REFRESH_THE_ACCOUNT_CHECK_YOUR_NETWORK_CONNECTION_AND_TRY_AGAIN_OR_LOG_IN_TO_THE_ACCOUNT_AGAIN: [&str; Lang::COUNT] = [
        "刷新账户失败，请检查网络连接后重试，或重新登录该账户", // zh_cn
        "重新整理帳戶失敗，請檢查網路連線後重試，或重新登入該帳戶", // zh_tw
        "アカウントの更新に失敗しました。ネットワーク接続を確認して再試行するか、もう一度ログインしてください", // ja_jp
        "계정을 새로 고치지 못했습니다. 네트워크 연결을 확인한 후 다시 시도하거나 계정에 다시 로그인하세요", // ko_kr
        "Das Konto konnte nicht aktualisiert werden. Prüfe die Netzwerkverbindung und versuche es erneut, oder melde dich erneut am Konto an", // de_de
        "Échec de l'actualisation du compte. Vérifie ta connexion réseau et réessaie, ou reconnecte-toi au compte", // fr_fr
        "No se pudo refrescar la cuenta. Comprueba tu conexión de red e inténtalo de nuevo, o vuelve a iniciar sesión en la cuenta", // es_es
        "Falha ao atualizar a conta. Verifique sua conexão com a internet e tente novamente, ou entre na conta novamente", // pt_br
        "Не удалось обновить аккаунт. Проверьте подключение к сети и повторите попытку или войдите в аккаунт заново", // ru_ru
        "Hesap yenilenemedi. Ağ bağlantını kontrol edip yeniden dene ya da hesaba yeniden giriş yap", // tr_tr
        "Nie udało się odświeżyć konta. Sprawdź połączenie sieciowe i spróbuj ponownie albo zaloguj się ponownie", // pl_pl
        "Failed to refresh the account. Check your network connection and try again, or log in to the account again", // en_us
    ];

    pub fn to_launch_the_game_you_must_have_added_at_least_one_microsoft_account() -> &'static str {
        pick(
            &TABLE_TO_LAUNCH_THE_GAME_YOU_MUST_HAVE_ADDED_AT_LEAST_ONE_MICROSOFT_ACCOUNT,
            active(),
        )
    }

    pub fn to_launch_the_game_you_must_have_added_at_least_one_microsoft_account_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_TO_LAUNCH_THE_GAME_YOU_MUST_HAVE_ADDED_AT_LEAST_ONE_MICROSOFT_ACCOUNT,
            lang,
        )
    }

    static TABLE_TO_LAUNCH_THE_GAME_YOU_MUST_HAVE_ADDED_AT_LEAST_ONE_MICROSOFT_ACCOUNT: [&str;
        Lang::COUNT] = [
        "要启动游戏，你必须至少已添加一个微软账户",        // zh_cn
        "要啟動遊戲，你必須至少已新增一個 Microsoft 帳戶", // zh_tw
        "ゲームを起動するには、少なくとも1つの Microsoft アカウントを追加する必要があります", // ja_jp
        "게임을 실행하려면 Microsoft 계정을 하나 이상 추가해야 합니다", // ko_kr
        "Um das Spiel zu starten, musst du mindestens ein Microsoft-Konto hinzugefügt haben", // de_de
        "Pour lancer le jeu, vous devez avoir ajouté au moins un compte Microsoft", // fr_fr
        "Para lanzar el juego, debes haber añadido al menos una cuenta de Microsoft", // es_es
        "Para iniciar o jogo, você precisa ter adicionado pelo menos uma conta da Microsoft", // pt_br
        "Чтобы запустить игру, нужно добавить хотя бы один аккаунт Microsoft", // ru_ru
        "Oyunu başlatmak için en az bir Microsoft hesabı eklemiş olmalısın",   // tr_tr
        "Aby uruchomić grę, musisz dodać co najmniej jedno konto Microsoft",   // pl_pl
        "To launch the game, you must have added at least one Microsoft account", // en_us
    ];

    pub fn to_launch_the_game_you_must_have_added_at_least_one_account() -> &'static str {
        pick(
            &TABLE_TO_LAUNCH_THE_GAME_YOU_MUST_HAVE_ADDED_AT_LEAST_ONE_ACCOUNT,
            active(),
        )
    }

    pub fn to_launch_the_game_you_must_have_added_at_least_one_account_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_TO_LAUNCH_THE_GAME_YOU_MUST_HAVE_ADDED_AT_LEAST_ONE_ACCOUNT,
            lang,
        )
    }

    static TABLE_TO_LAUNCH_THE_GAME_YOU_MUST_HAVE_ADDED_AT_LEAST_ONE_ACCOUNT: [&str; Lang::COUNT] = [
        "要启动游戏，你必须至少已添加一个帐户", // zh_cn
        "要啟動遊戲，你必須至少已新增一個帳戶", // zh_tw
        "ゲームを起動するには、少なくとも1つのアカウントを追加する必要があります", // ja_jp
        "게임을 실행하려면 계정을 하나 이상 추가해야 합니다", // ko_kr
        "Um das Spiel zu starten, musst du mindestens ein Konto hinzugefügt haben", // de_de
        "Pour lancer le jeu, vous devez avoir ajouté au moins un compte", // fr_fr
        "Para lanzar el juego, debes haber añadido al menos una cuenta", // es_es
        "Para iniciar o jogo, você precisa ter adicionado pelo menos uma conta", // pt_br
        "Чтобы запустить игру, нужно добавить хотя бы один аккаунт", // ru_ru
        "Oyunu başlatmak için en az bir hesap eklemiş olmalısın", // tr_tr
        "Aby uruchomić grę, musisz dodać co najmniej jedno konto", // pl_pl
        "To launch the game, you must have added at least one account", // en_us
    ];

    pub fn you_can_set_one_manually_in_the_instance_settings() -> &'static str {
        pick(
            &TABLE_YOU_CAN_SET_ONE_MANUALLY_IN_THE_INSTANCE_SETTINGS,
            active(),
        )
    }

    pub fn you_can_set_one_manually_in_the_instance_settings_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_YOU_CAN_SET_ONE_MANUALLY_IN_THE_INSTANCE_SETTINGS,
            lang,
        )
    }

    static TABLE_YOU_CAN_SET_ONE_MANUALLY_IN_THE_INSTANCE_SETTINGS: [&str; Lang::COUNT] = [
        "你可以在实例设置中手动指定一个",            // zh_cn
        "你可以在實例設定中手動指定一個",            // zh_tw
        "インスタンス設定でを手動で指定できます",    // ja_jp
        "인스턴스 설정에서 직접 지정할 수 있습니다", // ko_kr
        "Du kannst sie in den Instanzeinstellungen manuell festlegen", // de_de
        "Tu peux en définir une manuellement dans les paramètres de l'instance", // fr_fr
        "Puedes definir una manualmente en los ajustes de la instancia", // es_es
        "Você pode definir uma manualmente nas configurações da instância", // pt_br
        "Её можно указать вручную в настройках сборки", // ru_ru
        "Örnek ayarlarından elle bir tane belirtebilirsin", // tr_tr
        "Możesz ją wskazać ręcznie w ustawieniach instancji", // pl_pl
        "You can set one manually in the instance settings", // en_us
    ];
}

/// LaunchView strings.
pub mod launch_view {
    use super::super::{Lang, active, pick};

    pub fn auth_service() -> &'static str {
        pick(&TABLE_AUTH_SERVICE, active())
    }

    pub fn auth_service_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUTH_SERVICE, lang)
    }

    static TABLE_AUTH_SERVICE: [&str; Lang::COUNT] = [
        "登录认证服务",               // zh_cn
        "登入認證服務",               // zh_tw
        "認証サービス",               // ja_jp
        "인증 서비스",                // ko_kr
        "Auth-Dienst",                // de_de
        "Service d'authentification", // fr_fr
        "Servicio de autenticación",  // es_es
        "Serviço de autenticação",    // pt_br
        "Сервис авторизации",         // ru_ru
        "Kimlik doğrulama servisi",   // tr_tr
        "Serwis uwierzytelniania",    // pl_pl
        "Auth service",               // en_us
    ];

    pub fn cancel_launch() -> &'static str {
        pick(&TABLE_CANCEL_LAUNCH, active())
    }

    pub fn cancel_launch_in(lang: Lang) -> &'static str {
        pick(&TABLE_CANCEL_LAUNCH, lang)
    }

    static TABLE_CANCEL_LAUNCH: [&str; Lang::COUNT] = [
        "取消启动",               // zh_cn
        "取消啟動",               // zh_tw
        "起動をキャンセル",       // ja_jp
        "실행 취소",              // ko_kr
        "Start abbrechen",        // de_de
        "Annuler le lancement",   // fr_fr
        "Cancelar inicio",        // es_es
        "Cancelar inicialização", // pt_br
        "Отменить запуск",        // ru_ru
        "Başlatmayı iptal et",    // tr_tr
        "Anuluj uruchamianie",    // pl_pl
        "Cancel launch",          // en_us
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

    pub fn error() -> &'static str {
        pick(&TABLE_ERROR, active())
    }

    pub fn error_in(lang: Lang) -> &'static str {
        pick(&TABLE_ERROR, lang)
    }

    static TABLE_ERROR: [&str; Lang::COUNT] = [
        "错误：{}",  // zh_cn
        "Error: {}", // zh_tw
        "Error: {}", // ja_jp
        "Error: {}", // ko_kr
        "Error: {}", // de_de
        "Error: {}", // fr_fr
        "Error: {}", // es_es
        "Error: {}", // pt_br
        "Error: {}", // ru_ru
        "Error: {}", // tr_tr
        "Error: {}", // pl_pl
        "Error: {}", // en_us
    ];

    pub fn game_started() -> &'static str {
        pick(&TABLE_GAME_STARTED, active())
    }

    pub fn game_started_in(lang: Lang) -> &'static str {
        pick(&TABLE_GAME_STARTED, lang)
    }

    static TABLE_GAME_STARTED: [&str; Lang::COUNT] = [
        "游戏已启动",              // zh_cn
        "遊戲已啟動",              // zh_tw
        "ゲームを起動しました",    // ja_jp
        "게임이 시작되었습니다",   // ko_kr
        "Spiel gestartet",         // de_de
        "Jeu lancé",               // fr_fr
        "Juego iniciado",          // es_es
        "Jogo iniciado",           // pt_br
        "Игра запущена",           // ru_ru
        "Oyun başladı",            // tr_tr
        "Gra została uruchomiona", // pl_pl
        "Game started",            // en_us
    ];

    pub fn generating_launch_script() -> &'static str {
        pick(&TABLE_GENERATING_LAUNCH_SCRIPT, active())
    }

    pub fn generating_launch_script_in(lang: Lang) -> &'static str {
        pick(&TABLE_GENERATING_LAUNCH_SCRIPT, lang)
    }

    static TABLE_GENERATING_LAUNCH_SCRIPT: [&str; Lang::COUNT] = [
        "生成启动脚本",                      // zh_cn
        "產生啟動腳本",                      // zh_tw
        "起動スクリプトを生成中",            // ja_jp
        "실행 스크립트 생성 중",             // ko_kr
        "Startskript wird erstellt",         // de_de
        "Génération du script de lancement", // fr_fr
        "Generando el script de inicio",     // es_es
        "Gerando script de inicialização",   // pt_br
        "Генерация сценария запуска",        // ru_ru
        "Başlatma betiği oluşturuluyor",     // tr_tr
        "Generowanie skryptu uruchamiania",  // pl_pl
        "Generating launch script",          // en_us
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

    pub fn preparing_to_launch() -> &'static str {
        pick(&TABLE_PREPARING_TO_LAUNCH, active())
    }

    pub fn preparing_to_launch_in(lang: Lang) -> &'static str {
        pick(&TABLE_PREPARING_TO_LAUNCH, lang)
    }

    static TABLE_PREPARING_TO_LAUNCH: [&str; Lang::COUNT] = [
        "准备启动",                     // zh_cn
        "準備啟動",                     // zh_tw
        "起動を準備中",                 // ja_jp
        "실행 준비 중",                 // ko_kr
        "Start wird vorbereitet",       // de_de
        "Préparation du lancement",     // fr_fr
        "Preparando el inicio",         // es_es
        "Preparando para iniciar",      // pt_br
        "Подготовка к запуску",         // ru_ru
        "Başlatmaya hazırlanılıyor",    // tr_tr
        "Przygotowywanie uruchomienia", // pl_pl
        "Preparing to launch",          // en_us
    ];

    pub fn profile_name() -> &'static str {
        pick(&TABLE_PROFILE_NAME, active())
    }

    pub fn profile_name_in(lang: Lang) -> &'static str {
        pick(&TABLE_PROFILE_NAME, lang)
    }

    static TABLE_PROFILE_NAME: [&str; Lang::COUNT] = [
        "档案名称",          // zh_cn
        "設定檔名稱",        // zh_tw
        "プロファイル名",    // ja_jp
        "프로필 이름",       // ko_kr
        "Profilname",        // de_de
        "Nom du profil",     // fr_fr
        "Nombre del perfil", // es_es
        "Nome do perfil",    // pt_br
        "Имя профиля",       // ru_ru
        "Profil adı",        // tr_tr
        "Nazwa profilu",     // pl_pl
        "Profile name",      // en_us
    ];

    pub fn refreshing_account() -> &'static str {
        pick(&TABLE_REFRESHING_ACCOUNT, active())
    }

    pub fn refreshing_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_REFRESHING_ACCOUNT, lang)
    }

    static TABLE_REFRESHING_ACCOUNT: [&str; Lang::COUNT] = [
        "刷新账户",                // zh_cn
        "重新整理帳戶",            // zh_tw
        "アカウントを更新中",      // ja_jp
        "계정 새로 고치는 중",     // ko_kr
        "Konto wird aktualisiert", // de_de
        "Actualisation du compte", // fr_fr
        "Actualizando cuenta",     // es_es
        "Atualizando conta",       // pt_br
        "Обновление аккаунта",     // ru_ru
        "Hesap yenileniyor",       // tr_tr
        "Odświeżanie konta",       // pl_pl
        "Refreshing account",      // en_us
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

    pub fn waiting_for_game_process_to_start() -> &'static str {
        pick(&TABLE_WAITING_FOR_GAME_PROCESS_TO_START, active())
    }

    pub fn waiting_for_game_process_to_start_in(lang: Lang) -> &'static str {
        pick(&TABLE_WAITING_FOR_GAME_PROCESS_TO_START, lang)
    }

    static TABLE_WAITING_FOR_GAME_PROCESS_TO_START: [&str; Lang::COUNT] = [
        "等待游戏进程启动",                               // zh_cn
        "等待遊戲程序啟動",                               // zh_tw
        "ゲームプロセスの起動を待機中",                   // ja_jp
        "게임 프로세스 시작 대기 중",                     // ko_kr
        "Auf Start des Spielprozesses wird gewartet",     // de_de
        "En attente du démarrage du processus du jeu",    // fr_fr
        "Esperando a que se inicie el proceso del juego", // es_es
        "Aguardando o processo do jogo iniciar",          // pt_br
        "Ожидание запуска процесса игры",                 // ru_ru
        "Oyun sürecinin başlaması bekleniyor",            // tr_tr
        "Oczekiwanie na start procesu gry",               // pl_pl
        "Waiting for game process to start",              // en_us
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
