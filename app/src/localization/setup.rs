// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The first-run setup wizard

/// SetupAddAccount strings.
pub mod setup_add_account {
    use super::super::{Lang, active, pick};

    pub fn account_added() -> &'static str {
        pick(&TABLE_ACCOUNT_ADDED, active())
    }

    pub fn account_added_in(lang: Lang) -> &'static str {
        pick(&TABLE_ACCOUNT_ADDED, lang)
    }

    static TABLE_ACCOUNT_ADDED: [&str; Lang::COUNT] = [
        "帐户已添加！",               // zh_cn
        "帳號已新增！",               // zh_tw
        "アカウントを追加しました！", // ja_jp
        "계정이 추가되었습니다!",     // ko_kr
        "Konto hinzugefügt!",         // de_de
        "Compte ajouté !",            // fr_fr
        "¡Cuenta añadida!",           // es_es
        "Conta adicionada!",          // pt_br
        "Аккаунт добавлен!",          // ru_ru
        "Hesap eklendi!",             // tr_tr
        "Dodano konto!",              // pl_pl
        "Account added!",             // en_us
    ];

    pub fn microsoft_official_account() -> &'static str {
        pick(&TABLE_MICROSOFT_OFFICIAL_ACCOUNT, active())
    }

    pub fn microsoft_official_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_MICROSOFT_OFFICIAL_ACCOUNT, lang)
    }

    static TABLE_MICROSOFT_OFFICIAL_ACCOUNT: [&str; Lang::COUNT] = [
        "微软（正版帐户）",                // zh_cn
        "Microsoft（正版帳號）",           // zh_tw
        "Microsoft（公式アカウント）",     // ja_jp
        "Microsoft (공식 계정)",           // ko_kr
        "Microsoft (Offizielles Konto)",   // de_de
        "Microsoft (compte officiel)",     // fr_fr
        "Microsoft (cuenta oficial)",      // es_es
        "Microsoft (conta oficial)",       // pt_br
        "Microsoft (официальный аккаунт)", // ru_ru
        "Microsoft (Resmi hesap)",         // tr_tr
        "Microsoft (konto oficjalne)",     // pl_pl
        "Microsoft (Official account)",    // en_us
    ];

    pub fn no_auth_service_offline_account() -> &'static str {
        pick(&TABLE_NO_AUTH_SERVICE_OFFLINE_ACCOUNT, active())
    }

    pub fn no_auth_service_offline_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_AUTH_SERVICE_OFFLINE_ACCOUNT, lang)
    }

    static TABLE_NO_AUTH_SERVICE_OFFLINE_ACCOUNT: [&str; Lang::COUNT] = [
        "无认证服务（离线帐户）",                               // zh_cn
        "無認證服務（離線帳號）",                               // zh_tw
        "認証サービスなし（オフラインアカウント）",             // ja_jp
        "인증 서비스 없음 (오프라인 계정)",                     // ko_kr
        "Kein Auth-Dienst (Offline-Konto)",                     // de_de
        "Aucun service d'authentification (compte hors ligne)", // fr_fr
        "Sin servicio de autenticación (cuenta sin conexión)",  // es_es
        "Sem serviço de autenticação (conta offline)",          // pt_br
        "Без сервиса авторизации (офлайн-аккаунт)",             // ru_ru
        "Kimlik doğrulama servisi yok (Çevrimdışı hesap)",      // tr_tr
        "Brak serwisu uwierzytelniania (konto offline)",        // pl_pl
        "No auth service (Offline account)",                    // en_us
    ];

    pub fn the_following_profile_has_been_set_as_default_the_launcher_will_use_this_profile_to_log_in_to_the_game_when_no_profile_is_assigned_to_an_instance()
    -> &'static str {
        pick(&TABLE_THE_FOLLOWING_PROFILE_HAS_BEEN_SET_AS_DEFAULT_THE_LAUNCHER_WILL_USE_THIS_PROFILE_TO_LOG_IN_TO_THE_GAME_WHEN_NO_PROFILE_IS_ASSIGNED_TO_AN_INSTANCE, active())
    }

    pub fn the_following_profile_has_been_set_as_default_the_launcher_will_use_this_profile_to_log_in_to_the_game_when_no_profile_is_assigned_to_an_instance_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_THE_FOLLOWING_PROFILE_HAS_BEEN_SET_AS_DEFAULT_THE_LAUNCHER_WILL_USE_THIS_PROFILE_TO_LOG_IN_TO_THE_GAME_WHEN_NO_PROFILE_IS_ASSIGNED_TO_AN_INSTANCE, lang)
    }

    static TABLE_THE_FOLLOWING_PROFILE_HAS_BEEN_SET_AS_DEFAULT_THE_LAUNCHER_WILL_USE_THIS_PROFILE_TO_LOG_IN_TO_THE_GAME_WHEN_NO_PROFILE_IS_ASSIGNED_TO_AN_INSTANCE: [&str; Lang::COUNT] = [
        "以下档案已设为默认档案。当你没有给实例设置要使用的档案时，启动器会使用此档案登录游戏", // zh_cn
        "以下設定檔已設為預設。當你沒有給實例設定要使用的設定檔時，啟動器會使用此設定檔登入遊戲", // zh_tw
        "以下のプロファイルがデフォルトとして設定されました。インスタンスにプロファイルが割り当てられていない場合、ランチャーはこのプロファイルを使用してゲームにログインします", // ja_jp
        "다음 프로필이 기본값으로 설정되었습니다. 인스턴스에 프로필이 지정되지 않은 경우, 런처는 이 프로필을 사용하여 게임에 로그인합니다", // ko_kr
        "Folgendes Profil wurde als Standard festgelegt. Der Launcher nutzt dieses Profil zur Anmeldung im Spiel, wenn einer Instanz kein Profil zugewiesen ist", // de_de
        "Le profil suivant a été défini par défaut. Le lanceur utilisera ce profil pour se connecter au jeu lorsqu'aucun profil n'est attribué à une instance", // fr_fr
        "El siguiente perfil se ha establecido como predeterminado. El launcher usará este perfil para iniciar sesión en el juego cuando ninguna instancia tenga asignado un perfil", // es_es
        "O seguinte perfil foi definido como padrão. O launcher usará este perfil para fazer login no jogo quando nenhum perfil estiver atribuído a uma instância", // pt_br
        "Следующий профиль установлен по умолчанию. Лаунчер будет использовать его для входа в игру, если сборке не назначен отдельный профиль", // ru_ru
        "Aşağıdaki profil varsayılan olarak ayarlandı. Bir örneğe profil atanmadığında başlatıcı, oyunda oturum açmak için bu profili kullanacak", // tr_tr
        "Poniższy profil został ustawiony jako domyślny. Launcher użyje go do logowania do gry, gdy żadna instancja nie ma przypisanego profilu", // pl_pl
        "The following profile has been set as default. The launcher will use this profile to log in to the game when no profile is assigned to an instance", // en_us
    ];

    pub fn yggdrasil_external_login() -> &'static str {
        pick(&TABLE_YGGDRASIL_EXTERNAL_LOGIN, active())
    }

    pub fn yggdrasil_external_login_in(lang: Lang) -> &'static str {
        pick(&TABLE_YGGDRASIL_EXTERNAL_LOGIN, lang)
    }

    static TABLE_YGGDRASIL_EXTERNAL_LOGIN: [&str; Lang::COUNT] = [
        "Yggdrasil（外置登录）",                // zh_cn
        "Yggdrasil（外置登入）",                // zh_tw
        "Yggdrasil（外部ログイン）",            // ja_jp
        "Yggdrasil (외부 로그인)",              // ko_kr
        "Yggdrasil (Externe Anmeldung)",        // de_de
        "Yggdrasil (connexion externe)",        // fr_fr
        "Yggdrasil (inicio de sesión externo)", // es_es
        "Yggdrasil (login externo)",            // pt_br
        "Yggdrasil (сторонний аккаунт)",        // ru_ru
        "Yggdrasil (Harici giriş)",             // tr_tr
        "Yggdrasil (logowanie zewnętrzne)",     // pl_pl
        "Yggdrasil (External login)",           // en_us
    ];
}

/// SetupImportInstances strings.
pub mod setup_import_instances {
    use super::super::{Lang, active, pick};

    pub fn an_error_occurred() -> &'static str {
        pick(&TABLE_AN_ERROR_OCCURRED, active())
    }

    pub fn an_error_occurred_in(lang: Lang) -> &'static str {
        pick(&TABLE_AN_ERROR_OCCURRED, lang)
    }

    static TABLE_AN_ERROR_OCCURRED: [&str; Lang::COUNT] = [
        "出现错误",                   // zh_cn
        "發生錯誤",                   // zh_tw
        "エラーが発生しました",       // ja_jp
        "오류가 발생했습니다",        // ko_kr
        "Ein Fehler ist aufgetreten", // de_de
        "Une erreur est survenue",    // fr_fr
        "Se ha producido un error",   // es_es
        "Ocorreu um erro",            // pt_br
        "Произошла ошибка",           // ru_ru
        "Bir hata oluştu",            // tr_tr
        "Wystąpił błąd",              // pl_pl
        "An error occurred",          // en_us
    ];

    pub fn create_instance_with_latest_release() -> &'static str {
        pick(&TABLE_CREATE_INSTANCE_WITH_LATEST_RELEASE, active())
    }

    pub fn create_instance_with_latest_release_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATE_INSTANCE_WITH_LATEST_RELEASE, lang)
    }

    static TABLE_CREATE_INSTANCE_WITH_LATEST_RELEASE: [&str; Lang::COUNT] = [
        "以最新正式版创建实例",                               // zh_cn
        "以最新正式版建立實例",                               // zh_tw
        "最新リリースでインスタンスを作成",                   // ja_jp
        "최신 정식 버전으로 인스턴스 생성",                   // ko_kr
        "Instanz mit neuestem Release erstellen",             // de_de
        "Créer une instance avec la dernière version stable", // fr_fr
        "Crear instancia con la última versión estable",      // es_es
        "Criar instância com a release mais recente",         // pt_br
        "Создать сборку с последним релизом",                 // ru_ru
        "En son kararlı sürümle örnek oluştur",               // tr_tr
        "Utwórz instancję z najnowszym wydaniem",             // pl_pl
        "Create instance with latest release",                // en_us
    ];

    pub fn create_instance_with_latest_snapshot() -> &'static str {
        pick(&TABLE_CREATE_INSTANCE_WITH_LATEST_SNAPSHOT, active())
    }

    pub fn create_instance_with_latest_snapshot_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATE_INSTANCE_WITH_LATEST_SNAPSHOT, lang)
    }

    static TABLE_CREATE_INSTANCE_WITH_LATEST_SNAPSHOT: [&str; Lang::COUNT] = [
        "以最新快照版创建实例",                        // zh_cn
        "以最新快照版建立實例",                        // zh_tw
        "最新スナップショットでインスタンスを作成",    // ja_jp
        "최신 스냅샷으로 인스턴스 생성",               // ko_kr
        "Instanz mit neuestem Snapshot erstellen",     // de_de
        "Créer une instance avec le dernier snapshot", // fr_fr
        "Crear instancia con la última snapshot",      // es_es
        "Criar instância com o snapshot mais recente", // pt_br
        "Создать сборку с последним снапшотом",        // ru_ru
        "En son anlık görüntüyle örnek oluştur",       // tr_tr
        "Utwórz instancję z najnowszym snapshotem",    // pl_pl
        "Create instance with latest snapshot",        // en_us
    ];

    pub fn creating() -> &'static str {
        pick(&TABLE_CREATING, active())
    }

    pub fn creating_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATING, lang)
    }

    static TABLE_CREATING: [&str; Lang::COUNT] = [
        "正在创建...",      // zh_cn
        "正在建立...",      // zh_tw
        "作成中...",        // ja_jp
        "생성하는 중...",   // ko_kr
        "Wird erstellt...", // de_de
        "Création...",      // fr_fr
        "Creando...",       // es_es
        "Criando...",       // pt_br
        "Создание...",      // ru_ru
        "Oluşturuluyor...", // tr_tr
        "Tworzenie...",     // pl_pl
        "Creating...",      // en_us
    ];

    pub fn if_you_re_new_to_minecraft_you_can_also_create_a_blank_instance_with_the_latest_version_right_away()
    -> &'static str {
        pick(&TABLE_IF_YOU_RE_NEW_TO_MINECRAFT_YOU_CAN_ALSO_CREATE_A_BLANK_INSTANCE_WITH_THE_LATEST_VERSION_RIGHT_AWAY, active())
    }

    pub fn if_you_re_new_to_minecraft_you_can_also_create_a_blank_instance_with_the_latest_version_right_away_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_IF_YOU_RE_NEW_TO_MINECRAFT_YOU_CAN_ALSO_CREATE_A_BLANK_INSTANCE_WITH_THE_LATEST_VERSION_RIGHT_AWAY, lang)
    }

    static TABLE_IF_YOU_RE_NEW_TO_MINECRAFT_YOU_CAN_ALSO_CREATE_A_BLANK_INSTANCE_WITH_THE_LATEST_VERSION_RIGHT_AWAY: [&str; Lang::COUNT] = [
        "如果你第一次接触 Minecraft，你也可以选择以最新 Minecraft 版本立刻创建空白实例", // zh_cn
        "如果你是第一次接觸 Minecraft，你也可以選擇以最新 Minecraft 版本立刻建立空白實例", // zh_tw
        "Minecraftが初めての方は、最新バージョンの空のインスタンスをすぐに作成することもできます", // ja_jp
        "Minecraft가 처음이라면, 최신 버전의 빈 인스턴스를 바로 만들 수도 있습니다", // ko_kr
        "Wenn du neu bei Minecraft bist, kannst du auch direkt eine leere Instanz mit der neuesten Version erstellen", // de_de
        "Si vous découvrez Minecraft, vous pouvez aussi créer tout de suite une instance vierge avec la dernière version", // fr_fr
        "Si eres nuevo en Minecraft, también puedes crear directamente una instancia vacía con la última versión", // es_es
        "Se você é novo no Minecraft, também pode criar uma instância em branco com a versão mais recente imediatamente", // pt_br
        "Если вы новичок в Minecraft, можете сразу создать пустую сборку последней версии", // ru_ru
        "Minecraft'ta yeniyseniz, en son sürümle hemen boş bir örnek de oluşturabilirsiniz", // tr_tr
        "Jeśli dopiero zaczynasz przygodę z Minecraft, możesz też od razu utworzyć pustą instancję z najnowszą wersją", // pl_pl
        "If you're new to Minecraft, you can also create a blank instance with the latest version right away", // en_us
    ];

    pub fn import_instances() -> &'static str {
        pick(&TABLE_IMPORT_INSTANCES, active())
    }

    pub fn import_instances_in(lang: Lang) -> &'static str {
        pick(&TABLE_IMPORT_INSTANCES, lang)
    }

    static TABLE_IMPORT_INSTANCES: [&str; Lang::COUNT] = [
        "导入实例",                 // zh_cn
        "匯入實例",                 // zh_tw
        "インスタンスのインポート", // ja_jp
        "인스턴스 가져오기",        // ko_kr
        "Instanzen importieren",    // de_de
        "Importer des instances",   // fr_fr
        "Importar instancias",      // es_es
        "Importar instâncias",      // pt_br
        "Импорт сборок",            // ru_ru
        "Örnekleri içe aktar",      // tr_tr
        "Import instancji",         // pl_pl
        "Import instances",         // en_us
    ];

    pub fn import_previously_played_instances_from_other_launchers_to_get_started_quickly()
    -> &'static str {
        pick(
            &TABLE_IMPORT_PREVIOUSLY_PLAYED_INSTANCES_FROM_OTHER_LAUNCHERS_TO_GET_STARTED_QUICKLY,
            active(),
        )
    }

    pub fn import_previously_played_instances_from_other_launchers_to_get_started_quickly_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_IMPORT_PREVIOUSLY_PLAYED_INSTANCES_FROM_OTHER_LAUNCHERS_TO_GET_STARTED_QUICKLY,
            lang,
        )
    }

    static TABLE_IMPORT_PREVIOUSLY_PLAYED_INSTANCES_FROM_OTHER_LAUNCHERS_TO_GET_STARTED_QUICKLY:
        [&str; Lang::COUNT] = [
        "你可以从其他启动器导入先前游玩的实例以便快速开始游戏", // zh_cn
        "你可以從其他啟動器匯入先前遊玩的實例，以便快速開始遊戲", // zh_tw
        "他のランチャーで使っていたインスタンスをインポートして、すぐに遊び始められます", // ja_jp
        "다른 런처에서 사용하던 인스턴스를 가져와 빠르게 시작하세요", // ko_kr
        "Importiere zuvor gespielte Instanzen aus anderen Launchern, um schnell loszulegen", // de_de
        "Importez les instances jouées précédemment depuis d'autres lanceurs pour démarrer rapidement", // fr_fr
        "Importa instancias que ya hayas usado en otros launchers para empezar rápido", // es_es
        "Importe instâncias já jogadas de outros launchers para começar rapidamente",   // pt_br
        "Импортируйте сборки из других лаунчеров, чтобы быстро начать игру",            // ru_ru
        "Daha önce oynanan örnekleri diğer başlatıcılardan içe aktararak hızlıca başlayın", // tr_tr
        "Zaimportuj wcześniej grane instancje z innych launcherów, aby szybko rozpocząć", // pl_pl
        "Import previously played instances from other launchers to get started quickly", // en_us
    ];

    pub fn latest_release() -> &'static str {
        pick(&TABLE_LATEST_RELEASE, active())
    }

    pub fn latest_release_in(lang: Lang) -> &'static str {
        pick(&TABLE_LATEST_RELEASE, lang)
    }

    static TABLE_LATEST_RELEASE: [&str; Lang::COUNT] = [
        "最新版本",                // zh_cn
        "最新正式版",              // zh_tw
        "最新リリース",            // ja_jp
        "최신 정식 버전",          // ko_kr
        "Neuestes Release",        // de_de
        "Dernière version stable", // fr_fr
        "Última versión estable",  // es_es
        "Release mais recente",    // pt_br
        "Последний релиз",         // ru_ru
        "En son kararlı sürüm",    // tr_tr
        "Najnowsze wydanie",       // pl_pl
        "Latest release",          // en_us
    ];

    pub fn latest_snapshot() -> &'static str {
        pick(&TABLE_LATEST_SNAPSHOT, active())
    }

    pub fn latest_snapshot_in(lang: Lang) -> &'static str {
        pick(&TABLE_LATEST_SNAPSHOT, lang)
    }

    static TABLE_LATEST_SNAPSHOT: [&str; Lang::COUNT] = [
        "最新快照",              // zh_cn
        "最新快照",              // zh_tw
        "最新スナップショット",  // ja_jp
        "최신 스냅샷",           // ko_kr
        "Neuester Snapshot",     // de_de
        "Dernier snapshot",      // fr_fr
        "Última snapshot",       // es_es
        "Snapshot mais recente", // pt_br
        "Последний снапшот",     // ru_ru
        "En son anlık görüntü",  // tr_tr
        "Najnowszy snapshot",    // pl_pl
        "Latest snapshot",       // en_us
    ];
}

/// SetupJavaSettings strings.
pub mod setup_java_settings {
    use super::super::{Lang, active, pick};

    pub fn conic_launcher_can_greatly_simplify_java_environment_configuration_enable_auto_install_java_runtime_to_avoid_manual_installation()
    -> &'static str {
        pick(&TABLE_CONIC_LAUNCHER_CAN_GREATLY_SIMPLIFY_JAVA_ENVIRONMENT_CONFIGURATION_ENABLE_AUTO_INSTALL_JAVA_RUNTIME_TO_AVOID_MANUAL_INSTALLATION, active())
    }

    pub fn conic_launcher_can_greatly_simplify_java_environment_configuration_enable_auto_install_java_runtime_to_avoid_manual_installation_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_CONIC_LAUNCHER_CAN_GREATLY_SIMPLIFY_JAVA_ENVIRONMENT_CONFIGURATION_ENABLE_AUTO_INSTALL_JAVA_RUNTIME_TO_AVOID_MANUAL_INSTALLATION, lang)
    }

    static TABLE_CONIC_LAUNCHER_CAN_GREATLY_SIMPLIFY_JAVA_ENVIRONMENT_CONFIGURATION_ENABLE_AUTO_INSTALL_JAVA_RUNTIME_TO_AVOID_MANUAL_INSTALLATION: [&str; Lang::COUNT] = [
        "Conic Launcher 能够极大地简化 Java 环境的配置。启用「自动安装 Java 运行环境」即可免于手动安装它们！", // zh_cn
        "Conic Launcher 能夠大幅簡化 Java 環境的設定。啟用「自動安裝 Java 執行環境」即可免於手動安裝！", // zh_tw
        "Conic Launcher を使えばJava環境の構築を大幅に簡略化できます。「Javaランタイムを自動インストール」を有効にして、手動インストールを不要にしましょう！", // ja_jp
        "Conic Launcher는 Java 환경 구성을 크게 간소화할 수 있습니다. \"Java 런타임 자동 설치\"를 활성화하여 수동 설치를 피하세요!", // ko_kr
        "Conic Launcher kann die Einrichtung der Java-Umgebung enorm vereinfachen. Aktiviere „Java-Laufzeitumgebung automatisch installieren“, um die manuelle Installation zu vermeiden!", // de_de
        "Conic Launcher peut grandement simplifier la configuration de l'environnement Java. Activez « Installation automatique du runtime Java » pour éviter une installation manuelle !", // fr_fr
        "Conic Launcher puede simplificar enormemente la configuración del entorno de Java. ¡Activa «Instalar automáticamente el runtime de Java» para evitar la instalación manual!", // es_es
        "O Conic Launcher pode simplificar muito a configuração do ambiente Java. Ative \"Instalar runtime do Java automaticamente\" para evitar a instalação manual!", // pt_br
        "Conic Launcher может значительно упростить настройку окружения Java. Включите «Автоустановку среды Java», чтобы не устанавливать ее вручную!", // ru_ru
        "Conic Launcher, Java ortamı yapılandırmasını büyük ölçüde basitleştirebilir. Manuel kurulumdan kaçınmak için \"Java çalışma ortamını otomatik kur\" seçeneğini etkinleştirin!", // tr_tr
        "Conic Launcher może znacznie uprościć konfigurację środowiska Java. Włącz opcję „Automatyczna instalacja środowiska Java”, aby uniknąć ręcznej instalacji!", // pl_pl
        "Conic Launcher can greatly simplify Java environment configuration. Enable \"Auto-install Java runtime\" to avoid manual installation!", // en_us
    ];

    pub fn java_settings() -> &'static str {
        pick(&TABLE_JAVA_SETTINGS, active())
    }

    pub fn java_settings_in(lang: Lang) -> &'static str {
        pick(&TABLE_JAVA_SETTINGS, lang)
    }

    static TABLE_JAVA_SETTINGS: [&str; Lang::COUNT] = [
        "Java 虚拟机设置",       // zh_cn
        "Java 設定",             // zh_tw
        "Javaの設定",            // ja_jp
        "Java 설정",             // ko_kr
        "Java-Einstellungen",    // de_de
        "Paramètres Java",       // fr_fr
        "Ajustes de Java",       // es_es
        "Configurações do Java", // pt_br
        "Настройки Java",        // ru_ru
        "Java ayarları",         // tr_tr
        "Ustawienia Java",       // pl_pl
        "Java settings",         // en_us
    ];

    pub fn note_auto_installation_of_java_may_not_be_available_on_the_current_platform_it_is_recommended_to_install_java_manually_and_disable_auto_install_java_runtime()
    -> &'static str {
        pick(&TABLE_NOTE_AUTO_INSTALLATION_OF_JAVA_MAY_NOT_BE_AVAILABLE_ON_THE_CURRENT_PLATFORM_IT_IS_RECOMMENDED_TO_INSTALL_JAVA_MANUALLY_AND_DISABLE_AUTO_INSTALL_JAVA_RUNTIME, active())
    }

    pub fn note_auto_installation_of_java_may_not_be_available_on_the_current_platform_it_is_recommended_to_install_java_manually_and_disable_auto_install_java_runtime_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_NOTE_AUTO_INSTALLATION_OF_JAVA_MAY_NOT_BE_AVAILABLE_ON_THE_CURRENT_PLATFORM_IT_IS_RECOMMENDED_TO_INSTALL_JAVA_MANUALLY_AND_DISABLE_AUTO_INSTALL_JAVA_RUNTIME, lang)
    }

    static TABLE_NOTE_AUTO_INSTALLATION_OF_JAVA_MAY_NOT_BE_AVAILABLE_ON_THE_CURRENT_PLATFORM_IT_IS_RECOMMENDED_TO_INSTALL_JAVA_MANUALLY_AND_DISABLE_AUTO_INSTALL_JAVA_RUNTIME: [&str; Lang::COUNT] = [
        "注意：当前平台可能无法自动安装 Java 运行环境，建议手动安装并禁用「自动安装 Java 运行环境」", // zh_cn
        "注意：目前平台可能無法自動安裝 Java 執行環境，建議手動安裝並停用「自動安裝 Java 執行環境」", // zh_tw
        "注意：現在のプラットフォームではJavaの自動インストールを利用できない場合があります。Javaを手動でインストールし、「Javaランタイムを自動インストール」を無効にすることをおすすめします", // ja_jp
        "참고: 현재 플랫폼에서는 Java 자동 설치가 지원되지 않을 수 있습니다. Java를 수동으로 설치하고 \"Java 런타임 자동 설치\"를 비활성화하는 것이 좋습니다", // ko_kr
        "Hinweis: Die automatische Installation von Java ist auf der aktuellen Plattform möglicherweise nicht verfügbar. Es empfiehlt sich, Java manuell zu installieren und „Java-Laufzeitumgebung automatisch installieren“ zu deaktivieren", // de_de
        "Remarque : l'installation automatique de Java peut être indisponible sur la plateforme actuelle. Il est recommandé d'installer Java manuellement et de désactiver « Installation automatique du runtime Java »", // fr_fr
        "Nota: Es posible que la instalación automática de Java no esté disponible en la plataforma actual. Se recomienda instalar Java manualmente y desactivar «Instalar automáticamente el runtime de Java»", // es_es
        "Observação: a instalação automática do Java pode não estar disponível na plataforma atual. Recomenda-se instalar o Java manualmente e desativar \"Instalar runtime do Java automaticamente\"", // pt_br
        "Примечание: автоустановка Java может быть недоступна на текущей платформе. Рекомендуется установить Java вручную и отключить «Автоустановку среды Java»", // ru_ru
        "Not: Java otomatik kurulumu geçerli platformda kullanılamayabilir. Java\\'yı elle kurmanız ve \"Java çalışma ortamını otomatik kur\" seçeneğini devre dışı bırakmanız önerilir", // tr_tr
        "Uwaga: automatyczna instalacja Java może być niedostępna na obecnej platformie. Zalecamy ręczną instalację Java i wyłączenie opcji „Automatyczna instalacja środowiska Java”", // pl_pl
        "Note: Auto-installation of Java may not be available on the current platform. It is recommended to install Java manually and disable \"Auto-install Java runtime\"", // en_us
    ];
}

/// SetupLanguage strings.
pub mod setup_language {
    use super::super::{Lang, active, pick};

    pub fn conic_launcher_is_highly_customizable_but_the_complex_settings_might_be_overwhelming()
    -> &'static str {
        pick(&TABLE_CONIC_LAUNCHER_IS_HIGHLY_CUSTOMIZABLE_BUT_THE_COMPLEX_SETTINGS_MIGHT_BE_OVERWHELMING, active())
    }

    pub fn conic_launcher_is_highly_customizable_but_the_complex_settings_might_be_overwhelming_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_CONIC_LAUNCHER_IS_HIGHLY_CUSTOMIZABLE_BUT_THE_COMPLEX_SETTINGS_MIGHT_BE_OVERWHELMING, lang)
    }

    static TABLE_CONIC_LAUNCHER_IS_HIGHLY_CUSTOMIZABLE_BUT_THE_COMPLEX_SETTINGS_MIGHT_BE_OVERWHELMING: [&str; Lang::COUNT] = [
        "Conic Launcher 是可高度自定义的启动器，但那些复杂的设置可能会让你不知所措。", // zh_cn
        "Conic Launcher 是可高度自訂的啟動器，但那些複雜的設定可能會讓你不知所措。", // zh_tw
        "Conic Launcher は高度にカスタマイズできますが、複雑な設定は難しく感じられるかもしれません。", // ja_jp
        "Conic Launcher는 높은 커스터마이즈를 지원하지만, 복잡한 설정이 부담스러울 수 있습니다.", // ko_kr
        "Conic Launcher lässt sich stark anpassen, doch die zahlreichen Einstellungen können überwältigend wirken.", // de_de
        "Conic Launcher est hautement personnalisable, mais ses nombreux réglages peuvent être déroutants.", // fr_fr
        "Conic Launcher es muy personalizable, pero sus opciones avanzadas pueden resultar abrumadoras.", // es_es
        "O Conic Launcher é altamente personalizável, mas as configurações avançadas podem ser intimidadoras.", // pt_br
        "Conic Launcher обладает широкими возможностями настройки, но сложные параметры могут показаться запутанными.", // ru_ru
        "Conic Launcher yüksek ölçüde özelleştirilebilir, ancak karmaşık ayarlar bunaltıcı olabilir.", // tr_tr
        "Conic Launcher jest bardzo konfigurowalny, ale rozbudowane ustawienia mogą być przytłaczające.", // pl_pl
        "Conic Launcher is highly customizable, but the complex settings might be overwhelming.", // en_us
    ];

    pub fn this_wizard_will_quickly_walk_you_through_some_important_settings_so_you_can_start_playing_right_away()
    -> &'static str {
        pick(&TABLE_THIS_WIZARD_WILL_QUICKLY_WALK_YOU_THROUGH_SOME_IMPORTANT_SETTINGS_SO_YOU_CAN_START_PLAYING_RIGHT_AWAY, active())
    }

    pub fn this_wizard_will_quickly_walk_you_through_some_important_settings_so_you_can_start_playing_right_away_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_THIS_WIZARD_WILL_QUICKLY_WALK_YOU_THROUGH_SOME_IMPORTANT_SETTINGS_SO_YOU_CAN_START_PLAYING_RIGHT_AWAY, lang)
    }

    static TABLE_THIS_WIZARD_WILL_QUICKLY_WALK_YOU_THROUGH_SOME_IMPORTANT_SETTINGS_SO_YOU_CAN_START_PLAYING_RIGHT_AWAY: [&str; Lang::COUNT] = [
        "这个指南将快速带你完成一些重要的设置项，以便待会儿你能够快速上手并启动你的游戏。", // zh_cn
        "這個精靈會快速帶你完成幾項重要的設定，讓你馬上就能開始遊玩。", // zh_tw
        "このウィザードで重要な設定を簡単に確認して、すぐにゲームを始めましょう。", // ja_jp
        "이 마법사가 중요한 설정을 빠르게 안내하여 바로 게임을 시작할 수 있도록 도와드립니다.", // ko_kr
        "Dieser Assistent führt dich schnell durch einige wichtige Einstellungen, damit du sofort losspielen kannst.", // de_de
        "Cet assistant vous présente rapidement quelques réglages importants afin que vous puissiez jouer sans attendre.", // fr_fr
        "Este asistente te guiará rápidamente por algunos ajustes importantes para que puedas empezar a jugar enseguida.", // es_es
        "Este assistente guiará você rapidamente por algumas configurações importantes para que você possa começar a jogar imediatamente.", // pt_br
        "Этот мастер быстро проведет вас по важным настройкам, чтобы вы могли сразу приступить к игре.", // ru_ru
        "Bu sihirbaz, hemen oynamaya başlayabilmeniz için bazı önemli ayarlarda size hızlıca yol gösterecek.", // tr_tr
        "Ten kreator szybko przeprowadzi Cię przez kilka ważnych ustawień, dzięki czemu od razu zaczniesz grać.", // pl_pl
        "This wizard will quickly walk you through some important settings so you can start playing right away.", // en_us
    ];

    pub fn welcome() -> &'static str {
        pick(&TABLE_WELCOME, active())
    }

    pub fn welcome_in(lang: Lang) -> &'static str {
        pick(&TABLE_WELCOME, lang)
    }

    static TABLE_WELCOME: [&str; Lang::COUNT] = [
        "欢迎",             // zh_cn
        "歡迎",             // zh_tw
        "ようこそ",         // ja_jp
        "환영합니다",       // ko_kr
        "Willkommen",       // de_de
        "Bienvenue",        // fr_fr
        "Bienvenido",       // es_es
        "Bem-vindo",        // pt_br
        "Добро пожаловать", // ru_ru
        "Hoş geldiniz",     // tr_tr
        "Witamy",           // pl_pl
        "Welcome",          // en_us
    ];

    pub fn welcome_to_the_first_run_setup_wizard() -> &'static str {
        pick(&TABLE_WELCOME_TO_THE_FIRST_RUN_SETUP_WIZARD, active())
    }

    pub fn welcome_to_the_first_run_setup_wizard_in(lang: Lang) -> &'static str {
        pick(&TABLE_WELCOME_TO_THE_FIRST_RUN_SETUP_WIZARD, lang)
    }

    static TABLE_WELCOME_TO_THE_FIRST_RUN_SETUP_WIZARD: [&str; Lang::COUNT] = [
        "欢迎来到首次启动设置指南页！",                             // zh_cn
        "歡迎來到首次啟動設定精靈！",                               // zh_tw
        "初回セットアップウィザードへようこそ！",                   // ja_jp
        "첫 실행 설정 마법사에 오신 것을 환영합니다!",              // ko_kr
        "Willkommen im Ersteinrichtungs-Assistenten!",              // de_de
        "Bienvenue dans l'assistant de première configuration !",   // fr_fr
        "¡Bienvenido al asistente de configuración inicial!",       // es_es
        "Seja bem-vindo ao assistente de configuração inicial!",    // pt_br
        "Добро пожаловать в мастер первоначальной настройки!",      // ru_ru
        "İlk açılış kurulum sihirbazına hoş geldiniz!",             // tr_tr
        "Witamy w kreatorze konfiguracji pierwszego uruchomienia!", // pl_pl
        "Welcome to the first-run setup wizard!",                   // en_us
    ];
}

/// SetupLaunchOptions strings.
pub mod setup_launch_options {
    use super::super::{Lang, active, pick};

    pub fn game_launch_options() -> &'static str {
        pick(&TABLE_GAME_LAUNCH_OPTIONS, active())
    }

    pub fn game_launch_options_in(lang: Lang) -> &'static str {
        pick(&TABLE_GAME_LAUNCH_OPTIONS, lang)
    }

    static TABLE_GAME_LAUNCH_OPTIONS: [&str; Lang::COUNT] = [
        "游戏启动选项",                    // zh_cn
        "遊戲啟動選項",                    // zh_tw
        "ゲームの起動オプション",          // ja_jp
        "게임 실행 옵션",                  // ko_kr
        "Startoptionen des Spiels",        // de_de
        "Options de lancement du jeu",     // fr_fr
        "Opciones de inicio del juego",    // es_es
        "Opções de inicialização do jogo", // pt_br
        "Параметры запуска игры",          // ru_ru
        "Oyun başlatma seçenekleri",       // tr_tr
        "Opcje uruchamiania gry",          // pl_pl
        "Game launch options",             // en_us
    ];

    pub fn here_are_some_basic_launch_options_you_can_change_more_options_later_in_settings_and_instance_specific_settings()
    -> &'static str {
        pick(&TABLE_HERE_ARE_SOME_BASIC_LAUNCH_OPTIONS_YOU_CAN_CHANGE_MORE_OPTIONS_LATER_IN_SETTINGS_AND_INSTANCE_SPECIFIC_SETTINGS, active())
    }

    pub fn here_are_some_basic_launch_options_you_can_change_more_options_later_in_settings_and_instance_specific_settings_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_HERE_ARE_SOME_BASIC_LAUNCH_OPTIONS_YOU_CAN_CHANGE_MORE_OPTIONS_LATER_IN_SETTINGS_AND_INSTANCE_SPECIFIC_SETTINGS, lang)
    }

    static TABLE_HERE_ARE_SOME_BASIC_LAUNCH_OPTIONS_YOU_CAN_CHANGE_MORE_OPTIONS_LATER_IN_SETTINGS_AND_INSTANCE_SPECIFIC_SETTINGS: [&str; Lang::COUNT] = [
        "这里列出了一些基本的启动选项。稍后你还可以在设置和实例独立设置中更改更多选项。", // zh_cn
        "這裡列出了一些基本的啟動選項。稍後你還可以在「設定」和實例獨立設定中變更更多選項。", // zh_tw
        "ここでは基本的な起動オプションを設定できます。さらに詳しいオプションは、後から設定画面やインスタンス個別の設定で変更できます。", // ja_jp
        "여기서 몇 가지 기본 실행 옵션을 설정합니다. 더 많은 옵션은 나중에 설정 및 인스턴스별 설정에서 변경할 수 있습니다.", // ko_kr
        "Dies sind einige grundlegende Startoptionen. Weitere Optionen kannst du später in den Einstellungen und in den instanzspezifischen Einstellungen ändern.", // de_de
        "Voici quelques options de lancement de base. Vous pourrez modifier davantage d'options plus tard dans les paramètres et dans les paramètres spécifiques à chaque instance.", // fr_fr
        "Estas son algunas opciones de inicio básicas. Podrás cambiar más opciones más adelante en Ajustes y en los ajustes específicos de cada instancia.", // es_es
        "Aqui estão algumas opções básicas de inicialização. Você pode alterar mais opções depois nas Configurações e nas configurações específicas da instância.", // pt_br
        "Это базовые параметры запуска. Позже вы сможете изменить больше опций в настройках лаунчера и отдельных сборок.", // ru_ru
        "Bunlar bazı temel başlatma seçenekleridir. Daha fazla seçeneği daha sonra Ayarlar'dan ve örneğe özel ayarlardan değiştirebilirsiniz.", // tr_tr
        "To podstawowe opcje uruchamiania. Więcej ustawień zmienisz później w Ustawieniach oraz w ustawieniach danej instancji.", // pl_pl
        "Here are some basic launch options. You can change more options later in Settings and instance-specific settings.", // en_us
    ];
}

/// SetupStorage strings.
pub mod setup_storage {
    use super::super::{Lang, active, pick};

    pub fn choose_where_conic_launcher_keeps_its_data_you_can_change_this_later_in_settings()
    -> &'static str {
        pick(
            &TABLE_CHOOSE_WHERE_CONIC_LAUNCHER_KEEPS_ITS_DATA_YOU_CAN_CHANGE_THIS_LATER_IN_SETTINGS,
            active(),
        )
    }

    pub fn choose_where_conic_launcher_keeps_its_data_you_can_change_this_later_in_settings_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_CHOOSE_WHERE_CONIC_LAUNCHER_KEEPS_ITS_DATA_YOU_CAN_CHANGE_THIS_LATER_IN_SETTINGS,
            lang,
        )
    }

    static TABLE_CHOOSE_WHERE_CONIC_LAUNCHER_KEEPS_ITS_DATA_YOU_CAN_CHANGE_THIS_LATER_IN_SETTINGS: [&str; Lang::COUNT] = [
        "选择 Conic Launcher 保存数据的位置。你可以稍后在设置中更改。", // zh_cn
        "選擇 Conic Launcher 儲存資料的位置。你可以稍後在設定中變更。", // zh_tw
        "Conic Launcher がデータを保存する場所を選択します。後で設定から変更できます。", // ja_jp
        "Conic Launcher가 데이터를 저장할 위치를 선택하세요. 나중에 설정에서 변경할 수 있습니다.", // ko_kr
        "Wähle, wo Conic Launcher seine Daten speichert. Du kannst das später in den Einstellungen ändern.", // de_de
        "Choisissez où Conic Launcher conserve ses données. Vous pourrez modifier cela plus tard dans les paramètres.", // fr_fr
        "Elige dónde guarda Conic Launcher sus datos. Puedes cambiarlo más tarde en los ajustes.", // es_es
        "Escolha onde o Conic Launcher guarda seus dados. Você pode alterar isso depois nas configurações.", // pt_br
        "Выберите, где Conic Launcher хранит свои данные. Это можно изменить позже в настройках.", // ru_ru
        "Conic Launcher'ın verilerini nerede saklayacağını seçin. Bunu daha sonra Ayarlar'dan değiştirebilirsiniz.", // tr_tr
        "Wybierz, gdzie Conic Launcher przechowuje swoje dane. Możesz to zmienić później w ustawieniach.", // pl_pl
        "Choose where Conic Launcher keeps its data. You can change this later in Settings.", // en_us
    ];

    pub fn data_storage() -> &'static str {
        pick(&TABLE_DATA_STORAGE, active())
    }

    pub fn data_storage_in(lang: Lang) -> &'static str {
        pick(&TABLE_DATA_STORAGE, lang)
    }

    static TABLE_DATA_STORAGE: [&str; Lang::COUNT] = [
        "数据存储",                // zh_cn
        "資料儲存",                // zh_tw
        "データの保存先",          // ja_jp
        "데이터 저장소",           // ko_kr
        "Datenspeicher",           // de_de
        "Stockage des données",    // fr_fr
        "Almacenamiento de datos", // es_es
        "Armazenamento de dados",  // pt_br
        "Хранилище данных",        // ru_ru
        "Veri depolama",           // tr_tr
        "Przechowywanie danych",   // pl_pl
        "Data storage",            // en_us
    ];

    pub fn instances_and_game_data() -> &'static str {
        pick(&TABLE_INSTANCES_AND_GAME_DATA, active())
    }

    pub fn instances_and_game_data_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTANCES_AND_GAME_DATA, lang)
    }

    static TABLE_INSTANCES_AND_GAME_DATA: [&str; Lang::COUNT] = [
        "实例与游戏数据",               // zh_cn
        "實例與遊戲資料",               // zh_tw
        "インスタンスとゲームデータ",   // ja_jp
        "인스턴스 및 게임 데이터",      // ko_kr
        "Instanzen und Spieldaten",     // de_de
        "Instances et données de jeu",  // fr_fr
        "Instancias y datos del juego", // es_es
        "Instâncias e dados do jogo",   // pt_br
        "Сборки и игровые данные",      // ru_ru
        "Örnekler ve oyun verileri",    // tr_tr
        "Instancje i dane gry",         // pl_pl
        "Instances and game data",      // en_us
    ];

    pub fn launcher_data() -> &'static str {
        pick(&TABLE_LAUNCHER_DATA, active())
    }

    pub fn launcher_data_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAUNCHER_DATA, lang)
    }

    static TABLE_LAUNCHER_DATA: [&str; Lang::COUNT] = [
        "启动器数据",          // zh_cn
        "啟動器資料",          // zh_tw
        "ランチャーのデータ",  // ja_jp
        "런처 데이터",         // ko_kr
        "Launcher-Daten",      // de_de
        "Données du launcher", // fr_fr
        "Datos del launcher",  // es_es
        "Dados do launcher",   // pt_br
        "Данные лаунчера",     // ru_ru
        "Başlatıcı verileri",  // tr_tr
        "Dane launchera",      // pl_pl
        "Launcher data",       // en_us
    ];

    pub fn minecraft_install() -> &'static str {
        pick(&TABLE_MINECRAFT_INSTALL, active())
    }

    pub fn minecraft_install_in(lang: Lang) -> &'static str {
        pick(&TABLE_MINECRAFT_INSTALL, lang)
    }

    static TABLE_MINECRAFT_INSTALL: [&str; Lang::COUNT] = [
        "Minecraft 安装",            // zh_cn
        "Minecraft 安裝",            // zh_tw
        "Minecraft インストール",    // ja_jp
        "Minecraft 설치",            // ko_kr
        "Minecraft-Installation",    // de_de
        "Installation de Minecraft", // fr_fr
        "Instalación de Minecraft",  // es_es
        "Instalação do Minecraft",   // pt_br
        "Установка Minecraft",       // ru_ru
        "Minecraft kurulumu",        // tr_tr
        "Instalacja Minecraft",      // pl_pl
        "Minecraft install",         // en_us
    ];
}

/// SetupTheme strings.
pub mod setup_theme {
    use super::super::{Lang, active, pick};

    pub fn choose_a_color_scheme() -> &'static str {
        pick(&TABLE_CHOOSE_A_COLOR_SCHEME, active())
    }

    pub fn choose_a_color_scheme_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHOOSE_A_COLOR_SCHEME, lang)
    }

    static TABLE_CHOOSE_A_COLOR_SCHEME: [&str; Lang::COUNT] = [
        "选择配色方案",                    // zh_cn
        "選擇配色方案",                    // zh_tw
        "カラースキームを選択",            // ja_jp
        "색 구성표 선택",                  // ko_kr
        "Farbschema wählen",               // de_de
        "Choisissez un thème de couleurs", // fr_fr
        "Elige un esquema de colores",     // es_es
        "Escolha um esquema de cores",     // pt_br
        "Выберите цветовую схему",         // ru_ru
        "Bir renk şeması seçin",           // tr_tr
        "Wybierz schemat kolorów",         // pl_pl
        "Choose a color scheme",           // en_us
    ];

    pub fn conic_launcher_supports_multiple_color_schemes_pick_one_that_suits_your_style()
    -> &'static str {
        pick(
            &TABLE_CONIC_LAUNCHER_SUPPORTS_MULTIPLE_COLOR_SCHEMES_PICK_ONE_THAT_SUITS_YOUR_STYLE,
            active(),
        )
    }

    pub fn conic_launcher_supports_multiple_color_schemes_pick_one_that_suits_your_style_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_CONIC_LAUNCHER_SUPPORTS_MULTIPLE_COLOR_SCHEMES_PICK_ONE_THAT_SUITS_YOUR_STYLE,
            lang,
        )
    }

    static TABLE_CONIC_LAUNCHER_SUPPORTS_MULTIPLE_COLOR_SCHEMES_PICK_ONE_THAT_SUITS_YOUR_STYLE:
        [&str; Lang::COUNT] = [
        "Conic Launcher 支持多种配色方案，你可以按自己的喜好选择一个。", // zh_cn
        "Conic Launcher 支援多種配色方案，你可以依照自己的喜好選擇。",   // zh_tw
        "Conic Launcher は複数のカラースキームに対応しています。お好みのものを選んでください。", // ja_jp
        "Conic Launcher는 다양한 색 구성표를 지원합니다. 취향에 맞는 것을 골라보세요.", // ko_kr
        "Conic Launcher unterstützt mehrere Farbschemata. Wähle eines, das zu deinem Stil passt.", // de_de
        "Conic Launcher prend en charge plusieurs thèmes de couleurs. Choisissez celui qui correspond à votre style.", // fr_fr
        "Conic Launcher admite varios esquemas de colores. Elige el que mejor encaje con tu estilo.", // es_es
        "O Conic Launcher oferece suporte a vários esquemas de cores. Escolha o que combina com seu estilo.", // pt_br
        "Conic Launcher поддерживает несколько цветовых схем. Выберите ту, что подходит вашему стилю.", // ru_ru
        "Conic Launcher birden fazla renk şemasını destekler. Tarzınıza uygun olanı seçin.", // tr_tr
        "Conic Launcher obsługuje wiele schematów kolorów. Wybierz ten, który najbardziej Ci odpowiada.", // pl_pl
        "Conic Launcher supports multiple color schemes. Pick one that suits your style.", // en_us
    ];

    pub fn follow_system_dark_mode() -> &'static str {
        pick(&TABLE_FOLLOW_SYSTEM_DARK_MODE, active())
    }

    pub fn follow_system_dark_mode_in(lang: Lang) -> &'static str {
        pick(&TABLE_FOLLOW_SYSTEM_DARK_MODE, lang)
    }

    static TABLE_FOLLOW_SYSTEM_DARK_MODE: [&str; Lang::COUNT] = [
        "跟随系统深色设置",                   // zh_cn
        "跟隨系統深色模式",                   // zh_tw
        "システムのダークモードに従う",       // ja_jp
        "시스템 다크 모드 따르기",            // ko_kr
        "Dunkelmodus des Systems übernehmen", // de_de
        "Suivre le mode sombre du système",   // fr_fr
        "Seguir el modo oscuro del sistema",  // es_es
        "Seguir modo escuro do sistema",      // pt_br
        "Следовать темной теме системы",      // ru_ru
        "Sistem karanlık modunu takip et",    // tr_tr
        "Zgodnie z ciemnym motywem systemu",  // pl_pl
        "Follow system dark mode",            // en_us
    ];

    pub fn uses_latte_when_the_system_is_set_to_light_mode_otherwise_uses_mocha() -> &'static str {
        pick(
            &TABLE_USES_LATTE_WHEN_THE_SYSTEM_IS_SET_TO_LIGHT_MODE_OTHERWISE_USES_MOCHA,
            active(),
        )
    }

    pub fn uses_latte_when_the_system_is_set_to_light_mode_otherwise_uses_mocha_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_USES_LATTE_WHEN_THE_SYSTEM_IS_SET_TO_LIGHT_MODE_OTHERWISE_USES_MOCHA,
            lang,
        )
    }

    static TABLE_USES_LATTE_WHEN_THE_SYSTEM_IS_SET_TO_LIGHT_MODE_OTHERWISE_USES_MOCHA: [&str;
        Lang::COUNT] = [
        "如果系统设置中设置为浅色，则使用 Latte ，否则使用 Mocha", // zh_cn
        "系統設定為淺色模式時使用 Latte ，否則使用 Mocha",         // zh_tw
        "システムがライトモードの場合は Latte、それ以外の場合は Mocha を使用します", // ja_jp
        "시스템이 라이트 모드일 때는 Latte를, 그 외에는 Mocha를 사용합니다", // ko_kr
        "Verwendet Latte, wenn das System im Hellmodus ist, andernfalls Mocha", // de_de
        "Utilise Latte lorsque le système est en mode clair, sinon Mocha", // fr_fr
        "Usa Latte cuando el sistema esté en modo claro y Mocha en caso contrario", // es_es
        "Usa Latte quando o sistema estiver em modo claro; caso contrário, usa Mocha", // pt_br
        "Используется Latte при светлой теме системы, в противном случае — Mocha", // ru_ru
        "Sistem açık moddayken Latte kullanır, aksi halde Mocha kullanır", // tr_tr
        "W jasnym trybie systemu używa motywu Latte, w przeciwnym razie Mocha", // pl_pl
        "Uses Latte when the system is set to light mode, otherwise uses Mocha", // en_us
    ];
}

/// SetupView strings.
pub mod setup_view {
    use super::super::{Lang, active, pick};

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
        "Atrás",  // es_es
        "Voltar", // pt_br
        "Назад",  // ru_ru
        "Geri",   // tr_tr
        "Wstecz", // pl_pl
        "Back",   // en_us
    ];

    pub fn customize_conic_launcher_to_suit_your_preferences() -> &'static str {
        pick(
            &TABLE_CUSTOMIZE_CONIC_LAUNCHER_TO_SUIT_YOUR_PREFERENCES,
            active(),
        )
    }

    pub fn customize_conic_launcher_to_suit_your_preferences_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_CUSTOMIZE_CONIC_LAUNCHER_TO_SUIT_YOUR_PREFERENCES,
            lang,
        )
    }

    static TABLE_CUSTOMIZE_CONIC_LAUNCHER_TO_SUIT_YOUR_PREFERENCES: [&str; Lang::COUNT] = [
        "调整 Conic Launcher 以更贴合你的习惯", // zh_cn
        "自訂 Conic Launcher 以符合你的偏好",   // zh_tw
        "Conic Launcher をお好みに合わせてカスタマイズしましょう", // ja_jp
        "Conic Launcher를 취향에 맞게 꾸며보세요", // ko_kr
        "Passe Conic Launcher an deine Vorlieben an", // de_de
        "Personnalisez Conic Launcher selon vos préférences", // fr_fr
        "Personaliza Conic Launcher según tus preferencias", // es_es
        "Personalize o Conic Launcher de acordo com suas preferências", // pt_br
        "Настройте Conic Launcher под себя",    // ru_ru
        "Conic Launcher'ı tercihlerinize göre özelleştirin", // tr_tr
        "Dostosuj Conic Launcher do swoich preferencji", // pl_pl
        "Customize Conic Launcher to suit your preferences", // en_us
    ];

    pub fn finish() -> &'static str {
        pick(&TABLE_FINISH, active())
    }

    pub fn finish_in(lang: Lang) -> &'static str {
        pick(&TABLE_FINISH, lang)
    }

    static TABLE_FINISH: [&str; Lang::COUNT] = [
        "完成",          // zh_cn
        "完成",          // zh_tw
        "完了",          // ja_jp
        "완료",          // ko_kr
        "Fertigstellen", // de_de
        "Terminer",      // fr_fr
        "Finalizar",     // es_es
        "Concluir",      // pt_br
        "Готово",        // ru_ru
        "Bitir",         // tr_tr
        "Zakończ",       // pl_pl
        "Finish",        // en_us
    ];

    pub fn first_run_setup() -> &'static str {
        pick(&TABLE_FIRST_RUN_SETUP, active())
    }

    pub fn first_run_setup_in(lang: Lang) -> &'static str {
        pick(&TABLE_FIRST_RUN_SETUP, lang)
    }

    static TABLE_FIRST_RUN_SETUP: [&str; Lang::COUNT] = [
        "首次启动设置",                         // zh_cn
        "首次啟動設定",                         // zh_tw
        "初回セットアップ",                     // ja_jp
        "첫 실행 설정",                         // ko_kr
        "Ersteinrichtung",                      // de_de
        "Première configuration",               // fr_fr
        "Configuración inicial",                // es_es
        "Configuração inicial",                 // pt_br
        "Первоначальная настройка",             // ru_ru
        "İlk açılış kurulumu",                  // tr_tr
        "Konfiguracja pierwszego uruchomienia", // pl_pl
        "First-run setup",                      // en_us
    ];

    pub fn let_s_get_started() -> &'static str {
        pick(&TABLE_LET_S_GET_STARTED, active())
    }

    pub fn let_s_get_started_in(lang: Lang) -> &'static str {
        pick(&TABLE_LET_S_GET_STARTED, lang)
    }

    static TABLE_LET_S_GET_STARTED: [&str; Lang::COUNT] = [
        "让我们开始吧！",         // zh_cn
        "讓我們開始吧！",         // zh_tw
        "さあ、はじめましょう！", // ja_jp
        "시작해볼까요?",          // ko_kr
        "Los geht's!",            // de_de
        "C'est parti !",          // fr_fr
        "¡Empecemos!",            // es_es
        "Vamos começar!",         // pt_br
        "Давайте начнем!",        // ru_ru
        "Hadi başlayalım!",       // tr_tr
        "Zaczynajmy!",            // pl_pl
        "Let's get started!",     // en_us
    ];

    pub fn next_add_account() -> &'static str {
        pick(&TABLE_NEXT_ADD_ACCOUNT, active())
    }

    pub fn next_add_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEXT_ADD_ACCOUNT, lang)
    }

    static TABLE_NEXT_ADD_ACCOUNT: [&str; Lang::COUNT] = [
        "下一个（添加帐户）",          // zh_cn
        "下一個（新增帳號）",          // zh_tw
        "次へ（アカウントの追加）",    // ja_jp
        "다음 (계정 추가)",            // ko_kr
        "Weiter (Konto hinzufügen)",   // de_de
        "Suivant (Ajouter un compte)", // fr_fr
        "Siguiente (Añadir cuenta)",   // es_es
        "Avançar (Adicionar conta)",   // pt_br
        "Далее (Добавить аккаунт)",    // ru_ru
        "Sonraki (Hesap ekle)",        // tr_tr
        "Dalej (Dodaj konto)",         // pl_pl
        "Next (Add account)",          // en_us
    ];

    pub fn next_color_scheme() -> &'static str {
        pick(&TABLE_NEXT_COLOR_SCHEME, active())
    }

    pub fn next_color_scheme_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEXT_COLOR_SCHEME, lang)
    }

    static TABLE_NEXT_COLOR_SCHEME: [&str; Lang::COUNT] = [
        "下一步（配色方案）",           // zh_cn
        "下一步（配色方案）",           // zh_tw
        "次へ（カラースキーム）",       // ja_jp
        "다음 (색 구성표)",             // ko_kr
        "Weiter (Farbschema)",          // de_de
        "Suivant (Schéma de couleurs)", // fr_fr
        "Siguiente (Esquema de color)", // es_es
        "Avançar (Esquema de cores)",   // pt_br
        "Далее (Цветовая схема)",       // ru_ru
        "İleri (Renk şeması)",          // tr_tr
        "Dalej (Schemat kolorów)",      // pl_pl
        "Next (Color scheme)",          // en_us
    ];

    pub fn next_import_instances() -> &'static str {
        pick(&TABLE_NEXT_IMPORT_INSTANCES, active())
    }

    pub fn next_import_instances_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEXT_IMPORT_INSTANCES, lang)
    }

    static TABLE_NEXT_IMPORT_INSTANCES: [&str; Lang::COUNT] = [
        "下一个（导入实例）",               // zh_cn
        "下一個（匯入實例）",               // zh_tw
        "次へ（インスタンスのインポート）", // ja_jp
        "다음 (인스턴스 가져오기)",         // ko_kr
        "Weiter (Instanzen importieren)",   // de_de
        "Suivant (Importer des instances)", // fr_fr
        "Siguiente (Importar instancias)",  // es_es
        "Avançar (Importar instâncias)",    // pt_br
        "Далее (Импорт сборок)",            // ru_ru
        "Sonraki (Örnekleri içe aktar)",    // tr_tr
        "Dalej (Import instancji)",         // pl_pl
        "Next (Import instances)",          // en_us
    ];

    pub fn next_java_settings() -> &'static str {
        pick(&TABLE_NEXT_JAVA_SETTINGS, active())
    }

    pub fn next_java_settings_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEXT_JAVA_SETTINGS, lang)
    }

    static TABLE_NEXT_JAVA_SETTINGS: [&str; Lang::COUNT] = [
        "下一个（Java 虚拟机设置）",       // zh_cn
        "下一個（Java 設定）",             // zh_tw
        "次へ（Javaの設定）",              // ja_jp
        "다음 (Java 설정)",                // ko_kr
        "Weiter (Java-Einstellungen)",     // de_de
        "Suivant (Paramètres Java)",       // fr_fr
        "Siguiente (Ajustes de Java)",     // es_es
        "Avançar (Configurações do Java)", // pt_br
        "Далее (Настройки Java)",          // ru_ru
        "Sonraki (Java ayarları)",         // tr_tr
        "Dalej (Ustawienia Java)",         // pl_pl
        "Next (Java settings)",            // en_us
    ];

    pub fn next_launch_options() -> &'static str {
        pick(&TABLE_NEXT_LAUNCH_OPTIONS, active())
    }

    pub fn next_launch_options_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEXT_LAUNCH_OPTIONS, lang)
    }

    static TABLE_NEXT_LAUNCH_OPTIONS: [&str; Lang::COUNT] = [
        "下一个（游戏启动选项）",            // zh_cn
        "下一個（遊戲啟動選項）",            // zh_tw
        "次へ（起動オプション）",            // ja_jp
        "다음 (실행 옵션)",                  // ko_kr
        "Weiter (Startoptionen)",            // de_de
        "Suivant (Options de lancement)",    // fr_fr
        "Siguiente (Opciones de inicio)",    // es_es
        "Avançar (Opções de inicialização)", // pt_br
        "Далее (Параметры запуска)",         // ru_ru
        "Sonraki (Başlatma seçenekleri)",    // tr_tr
        "Dalej (Opcje uruchamiania)",        // pl_pl
        "Next (Launch options)",             // en_us
    ];
}
