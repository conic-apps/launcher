// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Accounts: the summary, the details page and the add-account flow

/// AccountAdd strings.
pub mod account_add {
    use super::super::{Lang, active, pick};

    pub fn sign_in() -> &'static str {
        pick(&TABLE_SIGN_IN, active())
    }

    pub fn sign_in_in(lang: Lang) -> &'static str {
        pick(&TABLE_SIGN_IN, lang)
    }

    static TABLE_SIGN_IN: [&str; Lang::COUNT] = [
        "登录",           // zh_cn
        "登入",           // zh_tw
        "ログイン",       // ja_jp
        "로그인",         // ko_kr
        "Anmelden",       // de_de
        "Se connecter",   // fr_fr
        "Iniciar sesión", // es_es
        "Entrar",         // pt_br
        "Войти",          // ru_ru
        "Giriş yap",      // tr_tr
        "Zaloguj się",    // pl_pl
        "Sign in",        // en_us
    ];

    pub fn microsoft_account_required() -> &'static str {
        pick(&TABLE_MICROSOFT_ACCOUNT_REQUIRED, active())
    }

    pub fn microsoft_account_required_in(lang: Lang) -> &'static str {
        pick(&TABLE_MICROSOFT_ACCOUNT_REQUIRED, lang)
    }

    static TABLE_MICROSOFT_ACCOUNT_REQUIRED: [&str; Lang::COUNT] = [
        "需要先登录 Microsoft 帐户",                         // zh_cn
        "需要先登入 Microsoft 帳戶",                         // zh_tw
        "先に Microsoft アカウントでサインインしてください", // ja_jp
        "먼저 Microsoft 계정으로 로그인해야 합니다",         // ko_kr
        "Melde dich zuerst mit einem Microsoft-Konto an",    // de_de
        "Connectez-vous d'abord avec un compte Microsoft",   // fr_fr
        "Inicia sesión primero con una cuenta de Microsoft", // es_es
        "Entre primeiro com uma conta Microsoft",            // pt_br
        "Сначала войдите через аккаунт Microsoft",           // ru_ru
        "Önce bir Microsoft hesabıyla giriş yapın",          // tr_tr
        "Najpierw zaloguj się kontem Microsoft",             // pl_pl
        "Sign in with a Microsoft account first",            // en_us
    ];

    pub fn sign_in_with_microsoft() -> &'static str {
        pick(&TABLE_SIGN_IN_WITH_MICROSOFT, active())
    }

    pub fn sign_in_with_microsoft_in(lang: Lang) -> &'static str {
        pick(&TABLE_SIGN_IN_WITH_MICROSOFT, lang)
    }

    static TABLE_SIGN_IN_WITH_MICROSOFT: [&str; Lang::COUNT] = [
        "登录 Microsoft 帐户",                        // zh_cn
        "登入 Microsoft 帳戶",                        // zh_tw
        "Microsoft アカウントでサインイン",           // ja_jp
        "Microsoft 계정으로 로그인",                  // ko_kr
        "Mit Microsoft-Konto anmelden",               // de_de
        "Se connecter avec un compte Microsoft",      // fr_fr
        "Iniciar sesión con una cuenta de Microsoft", // es_es
        "Entrar com uma conta Microsoft",             // pt_br
        "Войти через аккаунт Microsoft",              // ru_ru
        "Microsoft hesabıyla giriş yap",              // tr_tr
        "Zaloguj się kontem Microsoft",               // pl_pl
        "Sign in with Microsoft account",             // en_us
    ];

    pub fn sign_in_with_yggdrasil() -> &'static str {
        pick(&TABLE_SIGN_IN_WITH_YGGDRASIL, active())
    }

    pub fn sign_in_with_yggdrasil_in(lang: Lang) -> &'static str {
        pick(&TABLE_SIGN_IN_WITH_YGGDRASIL, lang)
    }

    static TABLE_SIGN_IN_WITH_YGGDRASIL: [&str; Lang::COUNT] = [
        "通过第三方认证服务登录",                                      // zh_cn
        "透過第三方認證服務登入",                                      // zh_tw
        "サードパーティ認証サービスでサインイン",                      // ja_jp
        "서드파티 인증 서비스로 로그인",                               // ko_kr
        "Über einen Auth-Dienst eines Drittanbieters anmelden",        // de_de
        "Se connecter via un service d'authentification tiers",        // fr_fr
        "Iniciar sesión con un servicio de autenticación de terceros", // es_es
        "Entrar com um serviço de autenticação de terceiros",          // pt_br
        "Войти через сторонний сервис авторизации",                    // ru_ru
        "Üçüncü taraf kimlik doğrulama hizmetiyle giriş yap",          // tr_tr
        "Zaloguj się przez zewnętrzny serwis uwierzytelniania",        // pl_pl
        "Sign in with a third-party auth service",                     // en_us
    ];
}

/// AccountAddMicrosoft strings.
pub mod account_add_microsoft {
    use super::super::{Lang, active, pick};

    pub fn instead() -> &'static str {
        pick(&TABLE_INSTEAD, active())
    }

    pub fn instead_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSTEAD, lang)
    }

    static TABLE_INSTEAD: [&str; Lang::COUNT] = [
        " 登录。",        // zh_cn
        " 登入。",        // zh_tw
        "してください。", // ja_jp
        "하세요.",        // ko_kr
        ".",              // de_de
        " à la place.",   // fr_fr
        " en su lugar.",  // es_es
        ".",              // pt_br
        ".",              // ru_ru
        ".",              // tr_tr
        ".",              // pl_pl
        " instead.",      // en_us
    ];

    pub fn to_sign_in_with_your_browser_instead() -> &'static str {
        pick(&TABLE_TO_SIGN_IN_WITH_YOUR_BROWSER_INSTEAD, active())
    }

    pub fn to_sign_in_with_your_browser_instead_in(lang: Lang) -> &'static str {
        pick(&TABLE_TO_SIGN_IN_WITH_YOUR_BROWSER_INSTEAD, lang)
    }

    static TABLE_TO_SIGN_IN_WITH_YOUR_BROWSER_INSTEAD: [&str; Lang::COUNT] = [
        "以返回并使用系统浏览器登录。",                           // zh_cn
        "以改用瀏覽器登入。",                                     // zh_tw
        "すると、代わりにブラウザーでサインインできます。",       // ja_jp
        "하면 대신 브라우저로 로그인할 수 있습니다.",             // ko_kr
        ", um dich stattdessen im Browser anzumelden.",           // de_de
        " pour vous connecter avec votre navigateur à la place.", // fr_fr
        " para iniciar sesión con tu navegador en su lugar.",     // es_es
        " para entrar pelo navegador.",                           // pt_br
        ", чтобы вместо этого войти через браузер.",              // ru_ru
        ", bunun yerine tarayıcınızla oturum açmak için.",        // tr_tr
        ", aby zalogować się w przeglądarce.",                    // pl_pl
        " to sign in with your browser instead.",                 // en_us
    ];

    pub fn enter_the_device_code_below_and_sign_in_it_expires_in() -> &'static str {
        pick(
            &TABLE_ENTER_THE_DEVICE_CODE_BELOW_AND_SIGN_IN_IT_EXPIRES_IN,
            active(),
        )
    }

    pub fn enter_the_device_code_below_and_sign_in_it_expires_in_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_ENTER_THE_DEVICE_CODE_BELOW_AND_SIGN_IN_IT_EXPIRES_IN,
            lang,
        )
    }

    static TABLE_ENTER_THE_DEVICE_CODE_BELOW_AND_SIGN_IN_IT_EXPIRES_IN: [&str; Lang::COUNT] = [
        ", 输入下方设备代码并登录帐户。此代码将于 {} 后失效。", // zh_cn
        "，輸入下方裝置代碼並登入帳號。此代碼將於 {} 後失效。", // zh_tw
        "、下のデバイスコードを入力してサインインしてください。このコードは {} 後に失効します。", // ja_jp
        ", 아래 디바이스 코드를 입력해 로그인하세요. 이 코드는 {} 후에 만료됩니다.", // ko_kr
        ", gib den unten stehenden Gerätecode ein und melde dich an. Er läuft in {} ab.", // de_de
        ", saisissez le code d'appareil ci-dessous et connectez-vous. Il expire dans {}.", // fr_fr
        ", introduce el código de dispositivo de abajo e inicia sesión. Caduca en {}.", // es_es
        ", digite o código de dispositivo abaixo e entre. Ele expira em {}.",        // pt_br
        ", введите код устройства ниже и войдите. Он истечёт через {}.",             // ru_ru
        ", aşağıdaki cihaz kodunu girin ve oturum açın. {} içinde geçersiz olur.",   // tr_tr
        ", wpisz poniższy kod urządzenia i zaloguj się. Wygasa za {}.",              // pl_pl
        ", enter the device code below and sign in. It expires in {}.",              // en_us
    ];

    pub fn to_finish_signing_in_on_another_device() -> &'static str {
        pick(&TABLE_TO_FINISH_SIGNING_IN_ON_ANOTHER_DEVICE, active())
    }

    pub fn to_finish_signing_in_on_another_device_in(lang: Lang) -> &'static str {
        pick(&TABLE_TO_FINISH_SIGNING_IN_ON_ANOTHER_DEVICE, lang)
    }

    static TABLE_TO_FINISH_SIGNING_IN_ON_ANOTHER_DEVICE: [&str; Lang::COUNT] = [
        "。若要在其他设备上完成登录步骤，请 ",              // zh_cn
        "。若要在其他裝置上完成登入步驟，請 ",              // zh_tw
        "することもできます。別のデバイスで完了するには、", // ja_jp
        "할 수도 있습니다. 다른 기기에서 마치려면 ",        // ko_kr
        ". Um die Anmeldung auf einem anderen Gerät abzuschließen, ", // de_de
        ". Pour terminer la connexion sur un autre appareil, ", // fr_fr
        ". Para terminar de iniciar sesión en otro dispositivo, ", // es_es
        ". Para concluir o login em outro dispositivo, ",   // pt_br
        ". Чтобы завершить вход на другом устройстве, ",    // ru_ru
        ". Başka bir cihazda tamamlamak için ",             // tr_tr
        ". Aby dokończyć logowanie na innym urządzeniu, ",  // pl_pl
        ". To finish signing in on another device, ",       // en_us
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

    pub fn click_here() -> &'static str {
        pick(&TABLE_CLICK_HERE, active())
    }

    pub fn click_here_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLICK_HERE, lang)
    }

    static TABLE_CLICK_HERE: [&str; Lang::COUNT] = [
        "点击此处",         // zh_cn
        "點擊此處",         // zh_tw
        "こちらをクリック", // ja_jp
        "여기를 클릭",      // ko_kr
        "Hier klicken",     // de_de
        "Cliquez ici",      // fr_fr
        "Haz clic aquí",    // es_es
        "Clique aqui",      // pt_br
        "Нажмите здесь",    // ru_ru
        "Buraya tıklayın",  // tr_tr
        "Kliknij tutaj",    // pl_pl
        "Click here",       // en_us
    ];

    pub fn click_to_copy() -> &'static str {
        pick(&TABLE_CLICK_TO_COPY, active())
    }

    pub fn click_to_copy_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLICK_TO_COPY, lang)
    }

    static TABLE_CLICK_TO_COPY: [&str; Lang::COUNT] = [
        "点击复制",                   // zh_cn
        "點擊複製",                   // zh_tw
        "クリックしてコピー",         // ja_jp
        "클릭하여 복사",              // ko_kr
        "Zum Kopieren klicken",       // de_de
        "Cliquer pour copier",        // fr_fr
        "Haz clic para copiar",       // es_es
        "Clique para copiar",         // pt_br
        "Нажмите, чтобы скопировать", // ru_ru
        "Kopyalamak için tıklayın",   // tr_tr
        "Kliknij, aby skopiować",     // pl_pl
        "Click to copy",              // en_us
    ];

    pub fn clicking_log_in_opens_your_browser_to_sign_in_you_can_also() -> &'static str {
        pick(
            &TABLE_CLICKING_LOG_IN_OPENS_YOUR_BROWSER_TO_SIGN_IN_YOU_CAN_ALSO,
            active(),
        )
    }

    pub fn clicking_log_in_opens_your_browser_to_sign_in_you_can_also_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_CLICKING_LOG_IN_OPENS_YOUR_BROWSER_TO_SIGN_IN_YOU_CAN_ALSO,
            lang,
        )
    }

    static TABLE_CLICKING_LOG_IN_OPENS_YOUR_BROWSER_TO_SIGN_IN_YOU_CAN_ALSO: [&str; Lang::COUNT] = [
        "点击「登录」将打开浏览器以登录，你也可以 ", // zh_cn
        "點擊「登入」將開啟瀏覽器以登入，你也可以 ", // zh_tw
        "「ログイン」をクリックするとブラウザーが開きます。", // ja_jp
        "\"로그인\"을 클릭하면 브라우저가 열립니다.", // ko_kr
        "Ein Klick auf „Anmelden“ öffnet deinen Browser. Du kannst auch ", // de_de
        "Cliquer sur « Se connecter » ouvre votre navigateur. Vous pouvez aussi ", // fr_fr
        "Al hacer clic en «Iniciar sesión» se abrirá tu navegador. También puedes ", // es_es
        "Clicar em “Entrar” abre o seu navegador. Você também pode ", // pt_br
        "Нажатие «Войти» откроет браузер. Вы также можете ", // ru_ru
        "\"Oturum aç\"a tıklamak tarayıcınızı açar. Ayrıca bağlantıyı ", // tr_tr
        "Kliknięcie „Zaloguj się” otworzy przeglądarkę. Możesz też ", // pl_pl
        "Clicking \"Log in\" opens your browser to sign in. You can also ", // en_us
    ];

    pub fn no_valid_sign_in_was_received_return_to_conic_launcher_to_sign_in_again() -> &'static str
    {
        pick(
            &TABLE_NO_VALID_SIGN_IN_WAS_RECEIVED_RETURN_TO_CONIC_LAUNCHER_TO_SIGN_IN_AGAIN,
            active(),
        )
    }

    pub fn no_valid_sign_in_was_received_return_to_conic_launcher_to_sign_in_again_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_NO_VALID_SIGN_IN_WAS_RECEIVED_RETURN_TO_CONIC_LAUNCHER_TO_SIGN_IN_AGAIN,
            lang,
        )
    }

    static TABLE_NO_VALID_SIGN_IN_WAS_RECEIVED_RETURN_TO_CONIC_LAUNCHER_TO_SIGN_IN_AGAIN: [&str;
        Lang::COUNT] = [
        "未收到有效的登录信息，请返回 Conic Launcher 重新登录。", // zh_cn
        "未收到有效的登入資訊，請返回 Conic Launcher 重新登入。", // zh_tw
        "有効なサインイン情報を受け取れませんでした。Conic Launcher に戻って再度サインインしてください。", // ja_jp
        "올바른 로그인 정보를 받지 못했습니다. Conic Launcher로 돌아가 다시 로그인하세요.", // ko_kr
        "Keine gültige Anmeldung erhalten. Kehre zu Conic Launcher zurück und melde dich erneut an.", // de_de
        "Aucune connexion valide n’a été reçue. Revenez à Conic Launcher et reconnectez-vous.", // fr_fr
        "No se recibió un inicio de sesión válido. Vuelve a Conic Launcher e inicia sesión de nuevo.", // es_es
        "Não foi recebido um login válido. Volte ao Conic Launcher e faça login novamente.", // pt_br
        "Не удалось получить действительные данные для входа. Вернитесь в Conic Launcher и войдите снова.", // ru_ru
        "Geçerli bir oturum bilgisi alınamadı. Conic Launcher’a dönüp yeniden oturum açın.", // tr_tr
        "Nie otrzymano prawidłowych danych logowania. Wróć do Conic Launchera i zaloguj się ponownie.", // pl_pl
        "No valid sign-in was received. Return to Conic Launcher to sign in again.", // en_us
    ];

    pub fn copied() -> &'static str {
        pick(&TABLE_COPIED, active())
    }

    pub fn copied_in(lang: Lang) -> &'static str {
        pick(&TABLE_COPIED, lang)
    }

    static TABLE_COPIED: [&str; Lang::COUNT] = [
        "已复制！",       // zh_cn
        "已複製！",       // zh_tw
        "コピーしました", // ja_jp
        "복사됨!",        // ko_kr
        "Kopiert!",       // de_de
        "Copié !",        // fr_fr
        "¡Copiado!",      // es_es
        "Copiado!",       // pt_br
        "Скопировано!",   // ru_ru
        "Kopyalandı!",    // tr_tr
        "Skopiowano!",    // pl_pl
        "Copied!",        // en_us
    ];

    pub fn finish_signing_in_in_your_browser_this_page_will_change_when_it_is_done() -> &'static str
    {
        pick(
            &TABLE_FINISH_SIGNING_IN_IN_YOUR_BROWSER_THIS_PAGE_WILL_CHANGE_WHEN_IT_IS_DONE,
            active(),
        )
    }

    pub fn finish_signing_in_in_your_browser_this_page_will_change_when_it_is_done_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_FINISH_SIGNING_IN_IN_YOUR_BROWSER_THIS_PAGE_WILL_CHANGE_WHEN_IT_IS_DONE,
            lang,
        )
    }

    static TABLE_FINISH_SIGNING_IN_IN_YOUR_BROWSER_THIS_PAGE_WILL_CHANGE_WHEN_IT_IS_DONE: [&str;
        Lang::COUNT] = [
        "请在浏览器中完成登录——完成后此页面会自动更新。", // zh_cn
        "請在瀏覽器中完成登入——完成後此頁面會自動更新。", // zh_tw
        "ブラウザでサインインを完了してください。完了するとこのページが更新されます。", // ja_jp
        "브라우저에서 로그인을 마친 뒤 이 페이지가 바뀌면 됩니다.", // ko_kr
        "Melde dich in deinem Browser an – diese Seite aktualisiert sich, sobald du fertig bist.", // de_de
        "Terminez la connexion dans votre navigateur — cette page se mettra à jour dès que ce sera fait.", // fr_fr
        "Completa el inicio de sesión en tu navegador: esta página se actualizará cuando termines.", // es_es
        "Conclua o login no seu navegador — esta página vai mudar quando terminar.", // pt_br
        "Завершите вход в браузере — эта страница обновится, когда всё будет готово.", // ru_ru
        "Oturumunuzu tarayıcınızda tamamlayın — bitince bu sayfa değişecek.",        // tr_tr
        "Dokończ logowanie w przeglądarce — ta strona zmieni się, gdy to nastąpi.",  // pl_pl
        "Finish signing in in your browser — this page will change when it is done.", // en_us
    ];

    pub fn getting_the_minecraft_access_token() -> &'static str {
        pick(&TABLE_GETTING_THE_MINECRAFT_ACCESS_TOKEN, active())
    }

    pub fn getting_the_minecraft_access_token_in(lang: Lang) -> &'static str {
        pick(&TABLE_GETTING_THE_MINECRAFT_ACCESS_TOKEN, lang)
    }

    static TABLE_GETTING_THE_MINECRAFT_ACCESS_TOKEN: [&str; Lang::COUNT] = [
        "正在获取 Minecraft 访问令牌",                // zh_cn
        "正在取得 Minecraft 存取權杖",                // zh_tw
        "Minecraft アクセストークンを取得しています", // ja_jp
        "Minecraft 액세스 토큰 가져오는 중",          // ko_kr
        "Minecraft-Zugriffstoken wird abgerufen",     // de_de
        "Obtention du jeton d'accès Minecraft",       // fr_fr
        "Obteniendo el token de acceso de Minecraft", // es_es
        "Obtendo o token de acesso do Minecraft",     // pt_br
        "Получение токена доступа Minecraft",         // ru_ru
        "Minecraft erişim belirteci alınıyor",        // tr_tr
        "Pobieranie tokenu dostępu Minecraft",        // pl_pl
        "Getting the Minecraft access token",         // en_us
    ];

    pub fn getting_the_access_token() -> &'static str {
        pick(&TABLE_GETTING_THE_ACCESS_TOKEN, active())
    }

    pub fn getting_the_access_token_in(lang: Lang) -> &'static str {
        pick(&TABLE_GETTING_THE_ACCESS_TOKEN, lang)
    }

    static TABLE_GETTING_THE_ACCESS_TOKEN: [&str; Lang::COUNT] = [
        "正在获取访问令牌",                 // zh_cn
        "正在取得存取權杖",                 // zh_tw
        "アクセストークンを取得しています", // ja_jp
        "액세스 토큰 가져오는 중",          // ko_kr
        "Zugriffstoken wird abgerufen",     // de_de
        "Obtention du jeton d'accès",       // fr_fr
        "Obteniendo el token de acceso",    // es_es
        "Obtendo o token de acesso",        // pt_br
        "Получение токена доступа",         // ru_ru
        "Erişim belirteci alınıyor",        // tr_tr
        "Pobieranie tokenu dostępu",        // pl_pl
        "Getting the access token",         // en_us
    ];

    pub fn getting_the_game_profile() -> &'static str {
        pick(&TABLE_GETTING_THE_GAME_PROFILE, active())
    }

    pub fn getting_the_game_profile_in(lang: Lang) -> &'static str {
        pick(&TABLE_GETTING_THE_GAME_PROFILE, lang)
    }

    static TABLE_GETTING_THE_GAME_PROFILE: [&str; Lang::COUNT] = [
        "正在获取游戏档案",                   // zh_cn
        "正在取得遊戲設定檔",                 // zh_tw
        "ゲームプロファイルを取得しています", // ja_jp
        "게임 프로필 가져오는 중",            // ko_kr
        "Spielprofil wird abgerufen",         // de_de
        "Obtention du profil de jeu",         // fr_fr
        "Obteniendo el perfil de juego",      // es_es
        "Obtendo o perfil de jogo",           // pt_br
        "Получение игрового профиля",         // ru_ru
        "Oyun profili alınıyor",              // tr_tr
        "Pobieranie profilu gry",             // pl_pl
        "Getting the game profile",           // en_us
    ];

    pub fn log_in() -> &'static str {
        pick(&TABLE_LOG_IN, active())
    }

    pub fn log_in_in(lang: Lang) -> &'static str {
        pick(&TABLE_LOG_IN, lang)
    }

    static TABLE_LOG_IN: [&str; Lang::COUNT] = [
        "登录",           // zh_cn
        "登入",           // zh_tw
        "ログイン",       // ja_jp
        "로그인",         // ko_kr
        "Anmelden",       // de_de
        "Se connecter",   // fr_fr
        "Iniciar sesión", // es_es
        "Entrar",         // pt_br
        "Войти",          // ru_ru
        "Oturum aç",      // tr_tr
        "Zaloguj się",    // pl_pl
        "Log in",         // en_us
    ];

    pub fn login_failed() -> &'static str {
        pick(&TABLE_LOGIN_FAILED, active())
    }

    pub fn login_failed_in(lang: Lang) -> &'static str {
        pick(&TABLE_LOGIN_FAILED, lang)
    }

    static TABLE_LOGIN_FAILED: [&str; Lang::COUNT] = [
        "登录失败：{}",                   // zh_cn
        "登入失敗：{}",                   // zh_tw
        "ログインに失敗しました：{}",     // ja_jp
        "로그인 실패: {}",                // ko_kr
        "Anmeldung fehlgeschlagen: {}",   // de_de
        "Échec de la connexion : {}",     // fr_fr
        "Error al iniciar sesión: {}",    // es_es
        "Falha no login: {}",             // pt_br
        "Не удалось войти: {}",           // ru_ru
        "Giriş başarısız: {}",            // tr_tr
        "Logowanie nie powiodło się: {}", // pl_pl
        "Login failed: {}",               // en_us
    ];

    pub fn login_link() -> &'static str {
        pick(&TABLE_LOGIN_LINK, active())
    }

    pub fn login_link_in(lang: Lang) -> &'static str {
        pick(&TABLE_LOGIN_LINK, lang)
    }

    static TABLE_LOGIN_LINK: [&str; Lang::COUNT] = [
        "登录链接：",                  // zh_cn
        "登入連結：",                  // zh_tw
        "ログインリンク：",            // ja_jp
        "로그인 링크:",                // ko_kr
        "Anmeldelink:",                // de_de
        "Lien de connexion :",         // fr_fr
        "Enlace de inicio de sesión:", // es_es
        "Link de login:",              // pt_br
        "Ссылка для входа:",           // ru_ru
        "Giriş bağlantısı:",           // tr_tr
        "Link do logowania:",          // pl_pl
        "Login link:",                 // en_us
    ];

    pub fn open_a_web_page_on_any_device() -> &'static str {
        pick(&TABLE_OPEN_A_WEB_PAGE_ON_ANY_DEVICE, active())
    }

    pub fn open_a_web_page_on_any_device_in(lang: Lang) -> &'static str {
        pick(&TABLE_OPEN_A_WEB_PAGE_ON_ANY_DEVICE, lang)
    }

    static TABLE_OPEN_A_WEB_PAGE_ON_ANY_DEVICE: [&str; Lang::COUNT] = [
        "使用任意设备打开网页 ",                              // zh_cn
        "使用任意裝置開啟網頁 ",                              // zh_tw
        "任意のデバイスで次のページを開き",                   // ja_jp
        "아무 기기에서 다음 페이지를 열고",                   // ko_kr
        "Öffne die Seite auf einem beliebigen Gerät – ",      // de_de
        "Ouvrez une page web sur n'importe quel appareil — ", // fr_fr
        "Abre una página web en cualquier dispositivo — ",    // es_es
        "Abra uma página da web em qualquer dispositivo — ",  // pt_br
        "Откройте страницу на любом устройстве — ",           // ru_ru
        "Herhangi bir cihazda şu sayfayı açın — ",            // tr_tr
        "Otwórz stronę na dowolnym urządzeniu — ",            // pl_pl
        "Open a web page on any device — ",                   // en_us
    ];

    pub fn preparing_to_log_in() -> &'static str {
        pick(&TABLE_PREPARING_TO_LOG_IN, active())
    }

    pub fn preparing_to_log_in_in(lang: Lang) -> &'static str {
        pick(&TABLE_PREPARING_TO_LOG_IN, lang)
    }

    static TABLE_PREPARING_TO_LOG_IN: [&str; Lang::COUNT] = [
        "正在准备登录",                   // zh_cn
        "正在準備登入",                   // zh_tw
        "ログインを準備しています",       // ja_jp
        "로그인 준비 중",                 // ko_kr
        "Anmeldung wird vorbereitet",     // de_de
        "Préparation de la connexion",    // fr_fr
        "Preparando el inicio de sesión", // es_es
        "Preparando o login",             // pt_br
        "Подготовка к входу",             // ru_ru
        "Giriş hazırlanıyor",             // tr_tr
        "Przygotowywanie logowania",      // pl_pl
        "Preparing to log in",            // en_us
    ];

    pub fn requesting_a_device_code() -> &'static str {
        pick(&TABLE_REQUESTING_A_DEVICE_CODE, active())
    }

    pub fn requesting_a_device_code_in(lang: Lang) -> &'static str {
        pick(&TABLE_REQUESTING_A_DEVICE_CODE, lang)
    }

    static TABLE_REQUESTING_A_DEVICE_CODE: [&str; Lang::COUNT] = [
        "正在请求设备代码",                     // zh_cn
        "正在請求裝置代碼",                     // zh_tw
        "デバイスコードを要求しています",       // ja_jp
        "디바이스 코드 요청 중",                // ko_kr
        "Gerätecode wird angefordert",          // de_de
        "Demande d'un code d'appareil",         // fr_fr
        "Solicitando un código de dispositivo", // es_es
        "Solicitando um código de dispositivo", // pt_br
        "Запрос кода устройства",               // ru_ru
        "Cihaz kodu isteniyor",                 // tr_tr
        "Żądanie kodu urządzenia",              // pl_pl
        "Requesting a device code",             // en_us
    ];

    pub fn saving_the_account() -> &'static str {
        pick(&TABLE_SAVING_THE_ACCOUNT, active())
    }

    pub fn saving_the_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_SAVING_THE_ACCOUNT, lang)
    }

    static TABLE_SAVING_THE_ACCOUNT: [&str; Lang::COUNT] = [
        "正在保存帐户信息",           // zh_cn
        "正在儲存帳號資訊",           // zh_tw
        "アカウントを保存しています", // ja_jp
        "계정 저장 중",               // ko_kr
        "Konto wird gespeichert",     // de_de
        "Enregistrement du compte",   // fr_fr
        "Guardando la cuenta",        // es_es
        "Salvando a conta",           // pt_br
        "Сохранение аккаунта",        // ru_ru
        "Hesap kaydediliyor",         // tr_tr
        "Zapisywanie konta",          // pl_pl
        "Saving the account",         // en_us
    ];

    pub fn sign_in_failed() -> &'static str {
        pick(&TABLE_SIGN_IN_FAILED, active())
    }

    pub fn sign_in_failed_in(lang: Lang) -> &'static str {
        pick(&TABLE_SIGN_IN_FAILED, lang)
    }

    static TABLE_SIGN_IN_FAILED: [&str; Lang::COUNT] = [
        "登录失败",                   // zh_cn
        "登入失敗",                   // zh_tw
        "サインインに失敗しました",   // ja_jp
        "로그인 실패",                // ko_kr
        "Anmeldung fehlgeschlagen",   // de_de
        "Échec de la connexion",      // fr_fr
        "Error al iniciar sesión",    // es_es
        "Falha no login",             // pt_br
        "Не удалось войти",           // ru_ru
        "Oturum açılamadı",           // tr_tr
        "Logowanie nie powiodło się", // pl_pl
        "Sign-in failed",             // en_us
    ];

    pub fn signed_in() -> &'static str {
        pick(&TABLE_SIGNED_IN, active())
    }

    pub fn signed_in_in(lang: Lang) -> &'static str {
        pick(&TABLE_SIGNED_IN, lang)
    }

    static TABLE_SIGNED_IN: [&str; Lang::COUNT] = [
        "登录成功",           // zh_cn
        "登入成功",           // zh_tw
        "サインインしました", // ja_jp
        "로그인 완료",        // ko_kr
        "Angemeldet",         // de_de
        "Connexion réussie",  // fr_fr
        "Sesión iniciada",    // es_es
        "Login efetuado",     // pt_br
        "Вход выполнен",      // ru_ru
        "Oturum açıldı",      // tr_tr
        "Zalogowano",         // pl_pl
        "Signed in",          // en_us
    ];

    pub fn signing_in_to_xbox() -> &'static str {
        pick(&TABLE_SIGNING_IN_TO_XBOX, active())
    }

    pub fn signing_in_to_xbox_in(lang: Lang) -> &'static str {
        pick(&TABLE_SIGNING_IN_TO_XBOX, lang)
    }

    static TABLE_SIGNING_IN_TO_XBOX: [&str; Lang::COUNT] = [
        "正在登录 Xbox",               // zh_cn
        "正在登入 Xbox",               // zh_tw
        "Xbox にサインインしています", // ja_jp
        "Xbox에 로그인 중",            // ko_kr
        "Anmeldung bei Xbox",          // de_de
        "Connexion à Xbox",            // fr_fr
        "Iniciando sesión en Xbox",    // es_es
        "Entrando no Xbox",            // pt_br
        "Вход в Xbox",                 // ru_ru
        "Xbox'a giriş yapılıyor",      // tr_tr
        "Logowanie do Xbox",           // pl_pl
        "Signing in to Xbox",          // en_us
    ];

    pub fn verifying_xsts() -> &'static str {
        pick(&TABLE_VERIFYING_XSTS, active())
    }

    pub fn verifying_xsts_in(lang: Lang) -> &'static str {
        pick(&TABLE_VERIFYING_XSTS, lang)
    }

    static TABLE_VERIFYING_XSTS: [&str; Lang::COUNT] = [
        "正在验证 XSTS",         // zh_cn
        "正在驗證 XSTS",         // zh_tw
        "XSTS を検証しています", // ja_jp
        "XSTS 확인 중",          // ko_kr
        "XSTS wird überprüft",   // de_de
        "Vérification de XSTS",  // fr_fr
        "Verificando XSTS",      // es_es
        "Verificando o XSTS",    // pt_br
        "Проверка XSTS",         // ru_ru
        "XSTS doğrulanıyor",     // tr_tr
        "Weryfikowanie XSTS",    // pl_pl
        "Verifying XSTS",        // en_us
    ];

    pub fn waiting_for_the_sign_in() -> &'static str {
        pick(&TABLE_WAITING_FOR_THE_SIGN_IN, active())
    }

    pub fn waiting_for_the_sign_in_in(lang: Lang) -> &'static str {
        pick(&TABLE_WAITING_FOR_THE_SIGN_IN, lang)
    }

    static TABLE_WAITING_FOR_THE_SIGN_IN: [&str; Lang::COUNT] = [
        "正在等待登录",                  // zh_cn
        "正在等待登入",                  // zh_tw
        "サインインを待っています",      // ja_jp
        "로그인 대기 중",                // ko_kr
        "Warten auf die Anmeldung",      // de_de
        "En attente de la connexion",    // fr_fr
        "Esperando el inicio de sesión", // es_es
        "Aguardando o login",            // pt_br
        "Ожидание входа",                // ru_ru
        "Oturum açılıyor",               // tr_tr
        "Oczekiwanie na logowanie",      // pl_pl
        "Waiting for the sign-in",       // en_us
    ];

    pub fn you_can_close_this_tab_and_go_back_to_conic_launcher() -> &'static str {
        pick(
            &TABLE_YOU_CAN_CLOSE_THIS_TAB_AND_GO_BACK_TO_CONIC_LAUNCHER,
            active(),
        )
    }

    pub fn you_can_close_this_tab_and_go_back_to_conic_launcher_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_YOU_CAN_CLOSE_THIS_TAB_AND_GO_BACK_TO_CONIC_LAUNCHER,
            lang,
        )
    }

    static TABLE_YOU_CAN_CLOSE_THIS_TAB_AND_GO_BACK_TO_CONIC_LAUNCHER: [&str; Lang::COUNT] = [
        "你可以关闭此标签页并返回 Conic Launcher。", // zh_cn
        "你可以關閉此分頁並返回 Conic Launcher。",   // zh_tw
        "このタブを閉じて、Conic Launcher に戻ってください。", // ja_jp
        "이 탭을 닫고 Conic Launcher로 돌아가세요.", // ko_kr
        "Du kannst diesen Tab schließen und zu Conic Launcher zurückkehren.", // de_de
        "Vous pouvez fermer cet onglet et revenir à Conic Launcher.", // fr_fr
        "Puedes cerrar esta pestaña y volver a Conic Launcher.", // es_es
        "Você pode fechar esta aba e voltar ao Conic Launcher.", // pt_br
        "Можно закрыть эту вкладку и вернуться в Conic Launcher.", // ru_ru
        "Bu sekmeyi kapatıp Conic Launcher’a geri dönebilirsiniz.", // tr_tr
        "Możesz zamknąć tę kartę i wrócić do Conic Launchera.", // pl_pl
        "You can close this tab and go back to Conic Launcher.", // en_us
    ];

    pub fn click_to_copy_the_link_below() -> &'static str {
        pick(&TABLE_CLICK_TO_COPY_THE_LINK_BELOW, active())
    }

    pub fn click_to_copy_the_link_below_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLICK_TO_COPY_THE_LINK_BELOW, lang)
    }

    static TABLE_CLICK_TO_COPY_THE_LINK_BELOW: [&str; Lang::COUNT] = [
        "点击复制下面的链接",                           // zh_cn
        "點擊複製下面的連結",                           // zh_tw
        "以下のリンクをクリックしてコピー",             // ja_jp
        "아래 링크를 클릭하여 복사",                    // ko_kr
        "den Link unten anklicken, um ihn zu kopieren", // de_de
        "cliquer pour copier le lien ci-dessous",       // fr_fr
        "hacer clic para copiar el enlace de abajo",    // es_es
        "clicar para copiar o link abaixo",             // pt_br
        "нажать, чтобы скопировать ссылку ниже",        // ru_ru
        "kopyalamak için tıklayın",                     // tr_tr
        "kliknąć, aby skopiować link poniżej",          // pl_pl
        "click to copy the link below",                 // en_us
    ];

    pub fn use_a_device_code() -> &'static str {
        pick(&TABLE_USE_A_DEVICE_CODE, active())
    }

    pub fn use_a_device_code_in(lang: Lang) -> &'static str {
        pick(&TABLE_USE_A_DEVICE_CODE, lang)
    }

    static TABLE_USE_A_DEVICE_CODE: [&str; Lang::COUNT] = [
        "通过设备代码",                  // zh_cn
        "使用裝置代碼",                  // zh_tw
        "デバイスコードを使用",          // ja_jp
        "디바이스 코드 사용",            // ko_kr
        "verwende einen Gerätecode",     // de_de
        "utiliser un code d'appareil",   // fr_fr
        "usar un código de dispositivo", // es_es
        "usar um código de dispositivo", // pt_br
        "используйте код устройства",    // ru_ru
        "cihaz kodu kullanın",           // tr_tr
        "użyj kodu urządzenia",          // pl_pl
        "use a device code",             // en_us
    ];

    pub fn minutes_seconds() -> &'static str {
        pick(&TABLE_MINUTES_SECONDS, active())
    }

    pub fn minutes_seconds_in(lang: Lang) -> &'static str {
        pick(&TABLE_MINUTES_SECONDS, lang)
    }

    static TABLE_MINUTES_SECONDS: [&str; Lang::COUNT] = [
        "{} 分 {} 秒",     // zh_cn
        "{} 分 {} 秒",     // zh_tw
        "{} 分 {} 秒",     // ja_jp
        "{}분 {}초",       // ko_kr
        "{} Min. {} Sek.", // de_de
        "{} min {} s",     // fr_fr
        "{} min {} s",     // es_es
        "{} min {} s",     // pt_br
        "{} мин {} с",     // ru_ru
        "{} dk {} sn",     // tr_tr
        "{} min {} s",     // pl_pl
        "{} min {} sec",   // en_us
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
        "{} s",    // es_es
        "{} s",    // pt_br
        "{} с",    // ru_ru
        "{} sn",   // tr_tr
        "{} s",    // pl_pl
        "{} sec",  // en_us
    ];

    pub fn complete_sign_in_in_the_opened_browser_window() -> &'static str {
        pick(
            &TABLE_COMPLETE_SIGN_IN_IN_THE_OPENED_BROWSER_WINDOW,
            active(),
        )
    }

    pub fn complete_sign_in_in_the_opened_browser_window_in(lang: Lang) -> &'static str {
        pick(&TABLE_COMPLETE_SIGN_IN_IN_THE_OPENED_BROWSER_WINDOW, lang)
    }

    static TABLE_COMPLETE_SIGN_IN_IN_THE_OPENED_BROWSER_WINDOW: [&str; Lang::COUNT] = [
        "请在打开的浏览器窗口中完成登录，或", // zh_cn
        "請在開啟的瀏覽器視窗中完成登入，或", // zh_tw
        "開いたブラウザーのウィンドウでサインインを完了するか、", // ja_jp
        "열린 브라우저 창에서 로그인을 완료하거나 ", // ko_kr
        "Schließe die Anmeldung im geöffneten Browserfenster ab oder ", // de_de
        "Terminez la connexion dans la fenêtre du navigateur ouverte ou ", // fr_fr
        "Completa el inicio de sesión en la ventana del navegador que se abrió o ", // es_es
        "Conclua o login na janela do navegador que foi aberta ou ", // pt_br
        "Завершите вход в открывшемся окне браузера или ", // ru_ru
        "Açılan tarayıcı penceresinde oturum açmayı tamamlayın veya ", // tr_tr
        "Dokończ logowanie w otwartym oknie przeglądarki lub ", // pl_pl
        "Complete the sign-in in the opened browser window, or ", // en_us
    ];

    pub fn complete_sign_in_in_the_opened_browser_window_end() -> &'static str {
        pick(
            &TABLE_COMPLETE_SIGN_IN_IN_THE_OPENED_BROWSER_WINDOW_END,
            active(),
        )
    }

    pub fn complete_sign_in_in_the_opened_browser_window_end_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_COMPLETE_SIGN_IN_IN_THE_OPENED_BROWSER_WINDOW_END,
            lang,
        )
    }

    static TABLE_COMPLETE_SIGN_IN_IN_THE_OPENED_BROWSER_WINDOW_END: [&str; Lang::COUNT] = [
        "",             // zh_cn
        "",             // zh_tw
        "してください", // ja_jp
        "하세요",       // ko_kr
        "",             // de_de
        "",             // fr_fr
        "",             // es_es
        "",             // pt_br
        "",             // ru_ru
        "",             // tr_tr
        "",             // pl_pl
        "",             // en_us
    ];

    pub fn sign_in_with_a_device_code() -> &'static str {
        pick(&TABLE_SIGN_IN_WITH_A_DEVICE_CODE, active())
    }

    pub fn sign_in_with_a_device_code_in(lang: Lang) -> &'static str {
        pick(&TABLE_SIGN_IN_WITH_A_DEVICE_CODE, lang)
    }

    static TABLE_SIGN_IN_WITH_A_DEVICE_CODE: [&str; Lang::COUNT] = [
        "使用设备代码登录",                           // zh_cn
        "使用裝置代碼登入",                           // zh_tw
        "デバイスコードでサインイン",                 // ja_jp
        "디바이스 코드로 로그인",                     // ko_kr
        "melde dich mit einem Gerätecode an",         // de_de
        "connectez-vous avec un code d'appareil",     // fr_fr
        "inicia sesión con un código de dispositivo", // es_es
        "entre com um código de dispositivo",         // pt_br
        "войдите с помощью кода устройства",          // ru_ru
        "cihaz koduyla giriş yapın",                  // tr_tr
        "zaloguj się kodem urządzenia",               // pl_pl
        "sign in with a device code",                 // en_us
    ];

    pub fn the_sign_in_was_cancelled_or_timed_out() -> &'static str {
        pick(&TABLE_THE_SIGN_IN_WAS_CANCELLED_OR_TIMED_OUT, active())
    }

    pub fn the_sign_in_was_cancelled_or_timed_out_in(lang: Lang) -> &'static str {
        pick(&TABLE_THE_SIGN_IN_WAS_CANCELLED_OR_TIMED_OUT, lang)
    }

    static TABLE_THE_SIGN_IN_WAS_CANCELLED_OR_TIMED_OUT: [&str; Lang::COUNT] = [
        "登录已取消或超时",                                    // zh_cn
        "登入已取消或逾時",                                    // zh_tw
        "サインインがキャンセルされたかタイムアウトしました",  // ja_jp
        "로그인이 취소되었거나 시간이 초과되었습니다",         // ko_kr
        "Die Anmeldung wurde abgebrochen oder ist abgelaufen", // de_de
        "La connexion a été annulée ou a expiré",              // fr_fr
        "El inicio de sesión se canceló o agotó el tiempo",    // es_es
        "O login foi cancelado ou expirou",                    // pt_br
        "Вход был отменён или истекло время ожидания",         // ru_ru
        "Oturum açma iptal edildi veya zaman aşımına uğradı",  // tr_tr
        "Logowanie zostało anulowane lub wygasło",             // pl_pl
        "The sign-in was cancelled or timed out",              // en_us
    ];
}

/// AccountAddOffline strings.
pub mod account_add_offline {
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

    pub fn create_offline_profile() -> &'static str {
        pick(&TABLE_CREATE_OFFLINE_PROFILE, active())
    }

    pub fn create_offline_profile_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATE_OFFLINE_PROFILE, lang)
    }

    static TABLE_CREATE_OFFLINE_PROFILE: [&str; Lang::COUNT] = [
        "创建离线档案",                 // zh_cn
        "建立離線設定檔",               // zh_tw
        "オフラインプロファイルを作成", // ja_jp
        "오프라인 프로필 만들기",       // ko_kr
        "Offline-Profil erstellen",     // de_de
        "Créer un profil hors ligne",   // fr_fr
        "Crear perfil sin conexión",    // es_es
        "Criar perfil offline",         // pt_br
        "Создать офлайн-профиль",       // ru_ru
        "Çevrimdışı profil oluştur",    // tr_tr
        "Utwórz profil offline",        // pl_pl
        "Create offline profile",       // en_us
    ];

    pub fn enable_advanced_settings() -> &'static str {
        pick(&TABLE_ENABLE_ADVANCED_SETTINGS, active())
    }

    pub fn enable_advanced_settings_in(lang: Lang) -> &'static str {
        pick(&TABLE_ENABLE_ADVANCED_SETTINGS, lang)
    }

    static TABLE_ENABLE_ADVANCED_SETTINGS: [&str; Lang::COUNT] = [
        "启用高级设置",                        // zh_cn
        "啟用進階設定",                        // zh_tw
        "詳細設定を有効にする",                // ja_jp
        "고급 설정 사용",                      // ko_kr
        "Erweiterte Einstellungen aktivieren", // de_de
        "Activer les paramètres avancés",      // fr_fr
        "Activar ajustes avanzados",           // es_es
        "Ativar configurações avançadas",      // pt_br
        "Включить дополнительные настройки",   // ru_ru
        "Gelişmiş ayarları etkinleştir",       // tr_tr
        "Włącz ustawienia zaawansowane",       // pl_pl
        "Enable advanced settings",            // en_us
    ];

    pub fn log_in_without_any_auth_service_skins_are_usually_invisible_in_multiplayer_and_servers_with_online_mode_enabled_will_not_let_you_join()
    -> &'static str {
        pick(&TABLE_LOG_IN_WITHOUT_ANY_AUTH_SERVICE_SKINS_ARE_USUALLY_INVISIBLE_IN_MULTIPLAYER_AND_SERVERS_WITH_ONLINE_MODE_ENABLED_WILL_NOT_LET_YOU_JOIN, active())
    }

    pub fn log_in_without_any_auth_service_skins_are_usually_invisible_in_multiplayer_and_servers_with_online_mode_enabled_will_not_let_you_join_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_LOG_IN_WITHOUT_ANY_AUTH_SERVICE_SKINS_ARE_USUALLY_INVISIBLE_IN_MULTIPLAYER_AND_SERVERS_WITH_ONLINE_MODE_ENABLED_WILL_NOT_LET_YOU_JOIN, lang)
    }

    static TABLE_LOG_IN_WITHOUT_ANY_AUTH_SERVICE_SKINS_ARE_USUALLY_INVISIBLE_IN_MULTIPLAYER_AND_SERVERS_WITH_ONLINE_MODE_ENABLED_WILL_NOT_LET_YOU_JOIN: [&str; Lang::COUNT] = [
        "不使用任何认证服务登录帐户。通常情况下，多人游戏中皮肤将不可见，且无法加入启用正版验证的服务器。", // zh_cn
        "不使用任何認證服務登入帳號。一般情況下，多人遊戲中外觀將不可見，且無法加入啟用正版驗證的伺服器。", // zh_tw
        "認証サービスを使わずにログインします。通常、マルチプレイではスキンが表示されず、正規アカウント認証が有効なサーバーには参加できません。", // ja_jp
        "인증 서비스 없이 로그인합니다. 일반적으로 멀티플레이에서 스킨이 보이지 않으며, 정품 인증이 켜진 서버에는 접속할 수 없습니다.", // ko_kr
        "Ohne Auth-Dienst anmelden. Im Mehrspielermodus sind Skins meist unsichtbar, und Server mit aktivierter Online-Modus-Prüfung lassen dich nicht beitreten.", // de_de
        "Se connecter sans service d'authentification. En multijoueur, les skins sont généralement invisibles et les serveurs en mode en ligne vous refuseront l'accès.", // fr_fr
        "Inicia sesión sin ningún servicio de autenticación. En multijugador los skins suelen ser invisibles, y los servidores con el modo en línea activado no te dejarán entrar.", // es_es
        "Entrar sem nenhum serviço de autenticação. No multijogador as skins geralmente ficam invisíveis, e servidores com o modo online ativado não vão deixar você entrar.", // pt_br
        "Вход без сервиса авторизации. В сетевой игре скины обычно не видны, а серверы с включённой проверкой лицензии не пустят вас.", // ru_ru
        "Kimlik doğrulama servisi olmadan giriş yapın. Çok oyunculu oyunlarda skinler genellikle görünmez ve çevrimiçi mod etkin sunucular sizi kabul etmez.", // tr_tr
        "Zaloguj się bez serwisu uwierzytelniania. W trybie wieloosobowym skórki są zwykle niewidoczne, a serwery z włączonym trybem online nie wpuszczą cię.", // pl_pl
        "Log in without any auth service. Skins are usually invisible in multiplayer, and servers with online-mode enabled will not let you join.", // en_us
    ];

    pub fn the_uuid_you_entered_is_not_valid() -> &'static str {
        pick(&TABLE_THE_UUID_YOU_ENTERED_IS_NOT_VALID, active())
    }

    pub fn the_uuid_you_entered_is_not_valid_in(lang: Lang) -> &'static str {
        pick(&TABLE_THE_UUID_YOU_ENTERED_IS_NOT_VALID, lang)
    }

    static TABLE_THE_UUID_YOU_ENTERED_IS_NOT_VALID: [&str; Lang::COUNT] = [
        "输入的 UUID 无效",                  // zh_cn
        "輸入的 UUID 無效",                  // zh_tw
        "入力した UUID は無効です",          // ja_jp
        "입력한 UUID가 올바르지 않습니다",   // ko_kr
        "Die eingegebene UUID ist ungültig", // de_de
        "L'UUID saisi n'est pas valide",     // fr_fr
        "El UUID introducido no es válido",  // es_es
        "O UUID informado não é válido",     // pt_br
        "Введённый UUID недействителен",     // ru_ru
        "Girdiğiniz UUID geçersiz",          // tr_tr
        "Podany UUID jest nieprawidłowy",    // pl_pl
        "The UUID you entered is not valid", // en_us
    ];

    pub fn the_unique_identifier_of_a_minecraft_player() -> &'static str {
        pick(&TABLE_THE_UNIQUE_IDENTIFIER_OF_A_MINECRAFT_PLAYER, active())
    }

    pub fn the_unique_identifier_of_a_minecraft_player_in(lang: Lang) -> &'static str {
        pick(&TABLE_THE_UNIQUE_IDENTIFIER_OF_A_MINECRAFT_PLAYER, lang)
    }

    static TABLE_THE_UNIQUE_IDENTIFIER_OF_A_MINECRAFT_PLAYER: [&str; Lang::COUNT] = [
        "Minecraft 玩家的唯一标识符",                        // zh_cn
        "Minecraft 玩家的唯一識別碼",                        // zh_tw
        "Minecraft プレイヤーの一意な識別子",                // ja_jp
        "Minecraft 플레이어의 고유 식별자",                  // ko_kr
        "Die eindeutige Kennung eines Minecraft-Spielers",   // de_de
        "L'identifiant unique d'un joueur Minecraft",        // fr_fr
        "El identificador único de un jugador de Minecraft", // es_es
        "O identificador único de um jogador de Minecraft",  // pt_br
        "Уникальный идентификатор игрока Minecraft",         // ru_ru
        "Bir Minecraft oyuncusunun benzersiz kimliği",       // tr_tr
        "Unikalny identyfikator gracza Minecraft",           // pl_pl
        "The unique identifier of a Minecraft player",       // en_us
    ];

    pub fn uuid() -> &'static str {
        pick(&TABLE_UUID, active())
    }

    pub fn uuid_in(lang: Lang) -> &'static str {
        pick(&TABLE_UUID, lang)
    }

    static TABLE_UUID: [&str; Lang::COUNT] = [
        "UUID", // zh_cn
        "UUID", // zh_tw
        "UUID", // ja_jp
        "UUID", // ko_kr
        "UUID", // de_de
        "UUID", // fr_fr
        "UUID", // es_es
        "UUID", // pt_br
        "UUID", // ru_ru
        "UUID", // tr_tr
        "UUID", // pl_pl
        "UUID", // en_us
    ];

    pub fn username() -> &'static str {
        pick(&TABLE_USERNAME, active())
    }

    pub fn username_in(lang: Lang) -> &'static str {
        pick(&TABLE_USERNAME, lang)
    }

    static TABLE_USERNAME: [&str; Lang::COUNT] = [
        "用户名",            // zh_cn
        "使用者名稱",        // zh_tw
        "ユーザー名",        // ja_jp
        "사용자 이름",       // ko_kr
        "Benutzername",      // de_de
        "Nom d'utilisateur", // fr_fr
        "Nombre de usuario", // es_es
        "Nome de usuário",   // pt_br
        "Имя пользователя",  // ru_ru
        "Kullanıcı adı",     // tr_tr
        "Nazwa użytkownika", // pl_pl
        "Username",          // en_us
    ];

    pub fn username_has_unsupported_characters() -> &'static str {
        pick(&TABLE_USERNAME_HAS_UNSUPPORTED_CHARACTERS, active())
    }

    pub fn username_has_unsupported_characters_in(lang: Lang) -> &'static str {
        pick(&TABLE_USERNAME_HAS_UNSUPPORTED_CHARACTERS, lang)
    }

    static TABLE_USERNAME_HAS_UNSUPPORTED_CHARACTERS: [&str; Lang::COUNT] = [
        "用户名包含不支持的字符，部分服务器可能无法进入游戏", // zh_cn
        "使用者名稱包含不支援的字元，部分伺服器可能無法進入遊戲", // zh_tw
        "ユーザー名に使用できない文字が含まれています。一部のサーバーに入れない可能性があります", // ja_jp
        "사용자 이름에 지원되지 않는 문자가 포함되어 있어 일부 서버에 접속하지 못할 수 있습니다", // ko_kr
        "Der Benutzername enthält nicht unterstützte Zeichen; manche Server lassen dich möglicherweise nicht spielen", // de_de
        "Le nom d'utilisateur contient des caractères non pris en charge ; certains serveurs peuvent vous refuser l'accès", // fr_fr
        "El nombre de usuario contiene caracteres no admitidos; es posible que algunos servidores no te permitan entrar", // es_es
        "O nome de usuário contém caracteres não suportados; alguns servidores podem impedir a entrada", // pt_br
        "Имя пользователя содержит неподдерживаемые символы; некоторые серверы могут не пустить в игру", // ru_ru
        "Kullanıcı adı desteklenmeyen karakterler içeriyor; bazı sunucular oyuna girmenize izin vermeyebilir", // tr_tr
        "Nazwa użytkownika zawiera nieobsługiwane znaki; niektóre serwery mogą uniemożliwić wejście do gry", // pl_pl
        "The username contains unsupported characters; some servers may not let you join", // en_us
    ];
}

/// AccountAddSelect strings.
pub mod account_add_select {
    use super::super::{Lang, active, pick};

    pub fn external() -> &'static str {
        pick(&TABLE_EXTERNAL, active())
    }

    pub fn external_in(lang: Lang) -> &'static str {
        pick(&TABLE_EXTERNAL, lang)
    }

    static TABLE_EXTERNAL: [&str; Lang::COUNT] = [
        "外置",       // zh_cn
        "外置",       // zh_tw
        "外部",       // ja_jp
        "외부",       // ko_kr
        "Extern",     // de_de
        "Externe",    // fr_fr
        "Externo",    // es_es
        "Externo",    // pt_br
        "Сторонний",  // ru_ru
        "Harici",     // tr_tr
        "Zewnętrzny", // pl_pl
        "External",   // en_us
    ];

    pub fn microsoft() -> &'static str {
        pick(&TABLE_MICROSOFT, active())
    }

    pub fn microsoft_in(lang: Lang) -> &'static str {
        pick(&TABLE_MICROSOFT, lang)
    }

    static TABLE_MICROSOFT: [&str; Lang::COUNT] = [
        "微软",      // zh_cn
        "Microsoft", // zh_tw
        "Microsoft", // ja_jp
        "Microsoft", // ko_kr
        "Microsoft", // de_de
        "Microsoft", // fr_fr
        "Microsoft", // es_es
        "Microsoft", // pt_br
        "Microsoft", // ru_ru
        "Microsoft", // tr_tr
        "Microsoft", // pl_pl
        "Microsoft", // en_us
    ];

    pub fn offline() -> &'static str {
        pick(&TABLE_OFFLINE, active())
    }

    pub fn offline_in(lang: Lang) -> &'static str {
        pick(&TABLE_OFFLINE, lang)
    }

    static TABLE_OFFLINE: [&str; Lang::COUNT] = [
        "离线",         // zh_cn
        "離線",         // zh_tw
        "オフライン",   // ja_jp
        "오프라인",     // ko_kr
        "Offline",      // de_de
        "Hors ligne",   // fr_fr
        "Sin conexión", // es_es
        "Offline",      // pt_br
        "Офлайн",       // ru_ru
        "Çevrimdışı",   // tr_tr
        "Offline",      // pl_pl
        "Offline",      // en_us
    ];
}

/// AccountAddYggdrasil strings.
pub mod account_add_yggdrasil {
    use super::super::{Lang, active, pick};

    pub fn added() -> &'static str {
        pick(&TABLE_ADDED, active())
    }

    pub fn added_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADDED, lang)
    }

    static TABLE_ADDED: [&str; Lang::COUNT] = [
        " (已添加)",      // zh_cn
        "（已新增）",     // zh_tw
        "（追加済み）",   // ja_jp
        " (추가됨)",      // ko_kr
        " (hinzugefügt)", // de_de
        " (ajouté)",      // fr_fr
        " (añadido)",     // es_es
        " (adicionado)",  // pt_br
        " (добавлен)",    // ru_ru
        " (eklendi)",     // tr_tr
        " (dodano)",      // pl_pl
        " (added)",       // en_us
    ];

    pub fn add_profiles() -> &'static str {
        pick(&TABLE_ADD_PROFILES, active())
    }

    pub fn add_profiles_in(lang: Lang) -> &'static str {
        pick(&TABLE_ADD_PROFILES, lang)
    }

    static TABLE_ADD_PROFILES: [&str; Lang::COUNT] = [
        "添加档案",            // zh_cn
        "新增設定檔",          // zh_tw
        "プロファイルを追加",  // ja_jp
        "프로필 추가",         // ko_kr
        "Profile hinzufügen",  // de_de
        "Ajouter les profils", // fr_fr
        "Añadir perfiles",     // es_es
        "Adicionar perfis",    // pt_br
        "Добавить профили",    // ru_ru
        "Profil ekle",         // tr_tr
        "Dodaj profile",       // pl_pl
        "Add profiles",        // en_us
    ];

    pub fn auth_server_address_api_root() -> &'static str {
        pick(&TABLE_AUTH_SERVER_ADDRESS_API_ROOT, active())
    }

    pub fn auth_server_address_api_root_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUTH_SERVER_ADDRESS_API_ROOT, lang)
    }

    static TABLE_AUTH_SERVER_ADDRESS_API_ROOT: [&str; Lang::COUNT] = [
        "认证服务器地址 (API root)",                          // zh_cn
        "認證伺服器位址 (API root)",                          // zh_tw
        "認証サーバーのアドレス (API root)",                  // ja_jp
        "인증 서버 주소 (API root)",                          // ko_kr
        "Adresse des Auth-Servers (API root)",                // de_de
        "Adresse du serveur d'authentification (API root)",   // fr_fr
        "Dirección del servidor de autenticación (API root)", // es_es
        "Endereço do servidor de autenticação (API root)",    // pt_br
        "Адрес сервера авторизации (API root)",               // ru_ru
        "Kimlik doğrulama sunucusu adresi (API root)",        // tr_tr
        "Adres serwera uwierzytelniania (API root)",          // pl_pl
        "Auth server address (API root)",                     // en_us
    ];

    pub fn auth_service() -> &'static str {
        pick(&TABLE_AUTH_SERVICE, active())
    }

    pub fn auth_service_in(lang: Lang) -> &'static str {
        pick(&TABLE_AUTH_SERVICE, lang)
    }

    static TABLE_AUTH_SERVICE: [&str; Lang::COUNT] = [
        "认证服务：{}",                    // zh_cn
        "認證服務：{}",                    // zh_tw
        "認証サービス：{}",                // ja_jp
        "인증 서비스: {}",                 // ko_kr
        "Auth-Dienst: {}",                 // de_de
        "Service d'authentification : {}", // fr_fr
        "Servicio de autenticación: {}",   // es_es
        "Serviço de autenticação: {}",     // pt_br
        "Сервис авторизации: {}",          // ru_ru
        "Kimlik doğrulama servisi: {}",    // tr_tr
        "Serwis uwierzytelniania: {}",     // pl_pl
        "Auth service: {}",                // en_us
    ];

    pub fn signing_in_to() -> &'static str {
        pick(&TABLE_SIGNING_IN_TO, active())
    }

    pub fn signing_in_to_in(lang: Lang) -> &'static str {
        pick(&TABLE_SIGNING_IN_TO, lang)
    }

    static TABLE_SIGNING_IN_TO: [&str; Lang::COUNT] = [
        "登录至 {}",              // zh_cn
        "登入至 {}",              // zh_tw
        "{} にサインイン",        // ja_jp
        "{}에 로그인",            // ko_kr
        "Bei {} anmelden",        // de_de
        "Se connecter à {}",      // fr_fr
        "Iniciar sesión en {}",   // es_es
        "Entrar em {}",           // pt_br
        "Войти в {}",             // ru_ru
        "{} hizmetine giriş yap", // tr_tr
        "Zaloguj się do {}",      // pl_pl
        "Sign in to {}",          // en_us
    ];

    pub fn insecure_credentials_warning() -> &'static str {
        pick(&TABLE_INSECURE_CREDENTIALS_WARNING, active())
    }

    pub fn insecure_credentials_warning_in(lang: Lang) -> &'static str {
        pick(&TABLE_INSECURE_CREDENTIALS_WARNING, lang)
    }

    static TABLE_INSECURE_CREDENTIALS_WARNING: [&str; Lang::COUNT] = [
        "由于该认证服务的缺陷，你的登录凭据将会被明文传输！", // zh_cn
        "由於該認證服務的缺陷，你的登入憑證將會被明文傳輸！", // zh_tw
        "この認証サービスの不備により、ログイン情報が平文で送信されます！", // ja_jp
        "이 인증 서비스의 결함으로 인해 로그인 자격 증명이 평문으로 전송됩니다!", // ko_kr
        "Aufgrund eines Mangels dieses Authentifizierungsdienstes werden deine Anmeldedaten im Klartext übertragen!", // de_de
        "En raison d'une faille de ce service d'authentification, vos identifiants de connexion seront transmis en clair !", // fr_fr
        "Debido a un defecto de este servicio de autenticación, ¡tus credenciales de inicio de sesión se transmitirán en texto plano!", // es_es
        "Devido a uma falha deste serviço de autenticação, suas credenciais de login serão transmitidas em texto simples!", // pt_br
        "Из-за недостатка этого сервиса авторизации ваши учётные данные будут переданы в открытом виде!", // ru_ru
        "Bu kimlik doğrulama hizmetinin kusuru nedeniyle giriş bilgileriniz düz metin olarak iletilecek!", // tr_tr
        "Z powodu wady tego serwisu uwierzytelniania Twoje dane logowania zostaną przesłane jawnym tekstem!", // pl_pl
        "Because of this auth service's flaw, your login credentials will be sent in plaintext!", // en_us
    ];

    pub fn invalid_credentials() -> &'static str {
        pick(&TABLE_INVALID_CREDENTIALS, active())
    }

    pub fn invalid_credentials_in(lang: Lang) -> &'static str {
        pick(&TABLE_INVALID_CREDENTIALS, lang)
    }

    static TABLE_INVALID_CREDENTIALS: [&str; Lang::COUNT] = [
        "邮箱或角色名或密码错误。",     // zh_cn
        "電子郵件或角色名或密碼錯誤。", // zh_tw
        "メールアドレス／キャラクター名またはパスワードが正しくありません。", // ja_jp
        "이메일/캐릭터 이름 또는 비밀번호가 올바르지 않습니다.", // ko_kr
        "E-Mail/Profilname oder Passwort ist falsch.", // de_de
        "L'e-mail/nom de profil ou le mot de passe est incorrect.", // fr_fr
        "El correo electrónico/nombre de perfil o la contraseña son incorrectos.", // es_es
        "E-mail/nome do perfil ou senha incorretos.", // pt_br
        "Неверная электронная почта/имя персонажа или пароль.", // ru_ru
        "E-posta/profil adı veya parola yanlış.", // tr_tr
        "Nieprawidłowy e-mail/nazwa profilu lub hasło.", // pl_pl
        "Incorrect email/profile name or password.", // en_us
    ];

    pub fn invalid_token() -> &'static str {
        pick(&TABLE_INVALID_TOKEN, active())
    }

    pub fn invalid_token_in(lang: Lang) -> &'static str {
        pick(&TABLE_INVALID_TOKEN, lang)
    }

    static TABLE_INVALID_TOKEN: [&str; Lang::COUNT] = [
        "登录凭据无效或已过期，请重新登录。", // zh_cn
        "登入憑證無效或已過期，請重新登入。", // zh_tw
        "ログイン情報が無効か期限切れです。もう一度サインインしてください。", // ja_jp
        "로그인 자격 증명이 유효하지 않거나 만료되었습니다. 다시 로그인하세요.", // ko_kr
        "Die Anmeldedaten sind ungültig oder abgelaufen. Bitte melde dich erneut an.", // de_de
        "Les identifiants de connexion sont invalides ou expirés. Veuillez vous reconnecter.", // fr_fr
        "Las credenciales de inicio de sesión no son válidas o han caducado. Vuelve a iniciar sesión.", // es_es
        "As credenciais de login são inválidas ou expiraram. Entre novamente.", // pt_br
        "Учётные данные для входа недействительны или истекли. Войдите снова.", // ru_ru
        "Giriş bilgileri geçersiz veya süresi dolmuş. Lütfen tekrar giriş yapın.", // tr_tr
        "Dane logowania są nieprawidłowe lub wygasły. Zaloguj się ponownie.",   // pl_pl
        "The login credentials are invalid or expired. Please sign in again.",  // en_us
    ];

    pub fn network_error() -> &'static str {
        pick(&TABLE_NETWORK_ERROR, active())
    }

    pub fn network_error_in(lang: Lang) -> &'static str {
        pick(&TABLE_NETWORK_ERROR, lang)
    }

    static TABLE_NETWORK_ERROR: [&str; Lang::COUNT] = [
        "无法连接到认证服务器，请检查网络连接或服务器地址。", // zh_cn
        "無法連線至認證伺服器，請檢查網路連線或伺服器位址。", // zh_tw
        "認証サーバーに接続できません。ネットワーク接続またはサーバーのアドレスを確認してください。", // ja_jp
        "인증 서버에 연결할 수 없습니다. 네트워크 연결이나 서버 주소를 확인하세요.", // ko_kr
        "Der Auth-Server ist nicht erreichbar. Prüfe deine Netzwerkverbindung oder die Serveradresse.", // de_de
        "Impossible de contacter le serveur d'authentification. Vérifiez votre connexion réseau ou l'adresse du serveur.", // fr_fr
        "No se pudo conectar con el servidor de autenticación. Comprueba tu conexión de red o la dirección del servidor.", // es_es
        "Não foi possível conectar ao servidor de autenticação. Verifique sua conexão de rede ou o endereço do servidor.", // pt_br
        "Не удалось подключиться к серверу авторизации. Проверьте сетевое подключение или адрес сервера.", // ru_ru
        "Kimlik doğrulama sunucusuna bağlanılamadı. Ağ bağlantınızı veya sunucu adresini kontrol edin.", // tr_tr
        "Nie można połączyć się z serwerem uwierzytelniania. Sprawdź połączenie sieciowe lub adres serwera.", // pl_pl
        "Could not connect to the auth server. Check your network connection or the server address.", // en_us
    ];

    pub fn invalid_response() -> &'static str {
        pick(&TABLE_INVALID_RESPONSE, active())
    }

    pub fn invalid_response_in(lang: Lang) -> &'static str {
        pick(&TABLE_INVALID_RESPONSE, lang)
    }

    static TABLE_INVALID_RESPONSE: [&str; Lang::COUNT] = [
        "认证服务器返回了无法识别的响应，请确认 API root 正确。", // zh_cn
        "認證伺服器傳回了無法辨識的回應，請確認 API root 正確。", // zh_tw
        "認証サーバーから認識できない応答が返されました。API root が正しいか確認してください。", // ja_jp
        "인증 서버가 알 수 없는 응답을 반환했습니다. API root가 올바른지 확인하세요.", // ko_kr
        "Der Auth-Server hat eine unbekannte Antwort zurückgegeben. Prüfe, ob der API root korrekt ist.", // de_de
        "Le serveur d'authentification a renvoyé une réponse non reconnue. Vérifiez que l'API root est correct.", // fr_fr
        "El servidor de autenticación devolvió una respuesta no reconocida. Comprueba que el API root sea correcto.", // es_es
        "O servidor de autenticação retornou uma resposta não reconhecida. Verifique se o API root está correto.", // pt_br
        "Сервер авторизации вернул нераспознанный ответ. Проверьте правильность API root.", // ru_ru
        "Kimlik doğrulama sunucusu tanınmayan bir yanıt döndürdü. API root'un doğru olduğundan emin olun.", // tr_tr
        "Serwer uwierzytelniania zwrócił nierozpoznaną odpowiedź. Sprawdź, czy API root jest poprawny.", // pl_pl
        "The auth server returned an unrecognized response. Check that the API root is correct.", // en_us
    ];

    pub fn invalid_api_root() -> &'static str {
        pick(&TABLE_INVALID_API_ROOT, active())
    }

    pub fn invalid_api_root_in(lang: Lang) -> &'static str {
        pick(&TABLE_INVALID_API_ROOT, lang)
    }

    static TABLE_INVALID_API_ROOT: [&str; Lang::COUNT] = [
        "认证服务器地址格式无效，请输入有效的 API root。", // zh_cn
        "認證伺服器位址格式無效，請輸入有效的 API root。", // zh_tw
        "認証サーバーのアドレスの形式が無効です。有効な API root を入力してください。", // ja_jp
        "인증 서버 주소 형식이 올바르지 않습니다. 올바른 API root를 입력하세요.", // ko_kr
        "Die Adresse des Auth-Servers ist ungültig. Gib einen gültigen API root ein.", // de_de
        "L'adresse du serveur d'authentification est invalide. Saisissez un API root valide.", // fr_fr
        "La dirección del servidor de autenticación no es válida. Introduce un API root válido.", // es_es
        "O endereço do servidor de autenticação é inválido. Insira um API root válido.", // pt_br
        "Неверный формат адреса сервера авторизации. Введите корректный API root.",      // ru_ru
        "Kimlik doğrulama sunucusu adresinin biçimi geçersiz. Geçerli bir API root girin.", // tr_tr
        "Format adresu serwera uwierzytelniania jest nieprawidłowy. Wpisz poprawny API root.", // pl_pl
        "The auth server address is invalid. Enter a valid API root.", // en_us
    ];

    pub fn invalid_ali() -> &'static str {
        pick(&TABLE_INVALID_ALI, active())
    }

    pub fn invalid_ali_in(lang: Lang) -> &'static str {
        pick(&TABLE_INVALID_ALI, lang)
    }

    static TABLE_INVALID_ALI: [&str; Lang::COUNT] = [
        "认证服务器的 API 地址指示无效，请联系服务器管理员。", // zh_cn
        "認證伺服器的 API 位址指示無效，請聯絡伺服器管理員。", // zh_tw
        "認証サーバーの API アドレス指示が無効です。サーバー管理者にお問い合わせください。", // ja_jp
        "인증 서버의 API 주소 지시가 올바르지 않습니다. 서버 관리자에게 문의하세요.", // ko_kr
        "Die API-Adressangabe des Auth-Servers ist ungültig. Wende dich an den Serveradministrator.", // de_de
        "L'indication d'adresse API du serveur d'authentification est invalide. Contactez l'administrateur du serveur.", // fr_fr
        "La indicación de dirección API del servidor de autenticación no es válida. Contacta con el administrador del servidor.", // es_es
        "A indicação de endereço da API do servidor de autenticação é inválida. Contate o administrador do servidor.", // pt_br
        "Указание адреса API сервера авторизации недействительно. Обратитесь к администратору сервера.", // ru_ru
        "Kimlik doğrulama sunucusunun API adres göstergesi geçersiz. Sunucu yöneticisine başvurun.", // tr_tr
        "Wskazanie adresu API serwera uwierzytelniania jest nieprawidłowe. Skontaktuj się z administratorem serwera.", // pl_pl
        "The auth server's API location indication is invalid. Contact the server administrator.", // en_us
    ];

    pub fn server_error() -> &'static str {
        pick(&TABLE_SERVER_ERROR, active())
    }

    pub fn server_error_in(lang: Lang) -> &'static str {
        pick(&TABLE_SERVER_ERROR, lang)
    }

    static TABLE_SERVER_ERROR: [&str; Lang::COUNT] = [
        "认证服务器返回了错误：{}",                                // zh_cn
        "認證伺服器傳回了錯誤：{}",                                // zh_tw
        "認証サーバーがエラーを返しました：{}",                    // ja_jp
        "인증 서버가 오류를 반환했습니다: {}",                     // ko_kr
        "Der Auth-Server hat einen Fehler gemeldet: {}",           // de_de
        "Le serveur d'authentification a renvoyé une erreur : {}", // fr_fr
        "El servidor de autenticación devolvió un error: {}",      // es_es
        "O servidor de autenticação retornou um erro: {}",         // pt_br
        "Сервер авторизации вернул ошибку: {}",                    // ru_ru
        "Kimlik doğrulama sunucusu bir hata döndürdü: {}",         // tr_tr
        "Serwer uwierzytelniania zwrócił błąd: {}",                // pl_pl
        "The auth server returned an error: {}",                   // en_us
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
        "Atrás",  // es_es
        "Voltar", // pt_br
        "Назад",  // ru_ru
        "Geri",   // tr_tr
        "Wstecz", // pl_pl
        "Back",   // en_us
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

    pub fn password() -> &'static str {
        pick(&TABLE_PASSWORD, active())
    }

    pub fn password_in(lang: Lang) -> &'static str {
        pick(&TABLE_PASSWORD, lang)
    }

    static TABLE_PASSWORD: [&str; Lang::COUNT] = [
        "密码",         // zh_cn
        "密碼",         // zh_tw
        "パスワード",   // ja_jp
        "비밀번호",     // ko_kr
        "Passwort",     // de_de
        "Mot de passe", // fr_fr
        "Contraseña",   // es_es
        "Senha",        // pt_br
        "Пароль",       // ru_ru
        "Parola",       // tr_tr
        "Hasło",        // pl_pl
        "Password",     // en_us
    ];

    pub fn connecting_to_server() -> &'static str {
        pick(&TABLE_CONNECTING_TO_SERVER, active())
    }

    pub fn connecting_to_server_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONNECTING_TO_SERVER, lang)
    }

    static TABLE_CONNECTING_TO_SERVER: [&str; Lang::COUNT] = [
        "连接认证服务器",                            // zh_cn
        "連線認證伺服器",                            // zh_tw
        "認証サーバーに接続",                        // ja_jp
        "인증 서버에 연결",                          // ko_kr
        "Mit Authentifizierungsserver verbinden",    // de_de
        "Connexion au serveur d'authentification",   // fr_fr
        "Conectar con el servidor de autenticación", // es_es
        "Conectar ao servidor de autenticação",      // pt_br
        "Подключение к серверу авторизации",         // ru_ru
        "Kimlik doğrulama sunucusuna bağlan",        // tr_tr
        "Połącz z serwerem uwierzytelniania",        // pl_pl
        "Connect to the auth server",                // en_us
    ];

    pub fn checking_credentials() -> &'static str {
        pick(&TABLE_CHECKING_CREDENTIALS, active())
    }

    pub fn checking_credentials_in(lang: Lang) -> &'static str {
        pick(&TABLE_CHECKING_CREDENTIALS, lang)
    }

    static TABLE_CHECKING_CREDENTIALS: [&str; Lang::COUNT] = [
        "检查登录凭据",                                   // zh_cn
        "檢查登入憑證",                                   // zh_tw
        "サインイン情報を確認",                           // ja_jp
        "로그인 정보 확인",                               // ko_kr
        "Anmeldedaten überprüfen",                        // de_de
        "Vérifier les identifiants de connexion",         // fr_fr
        "Comprobar las credenciales de inicio de sesión", // es_es
        "Verificar as credenciais de login",              // pt_br
        "Проверка учётных данных для входа",              // ru_ru
        "Giriş bilgilerini kontrol et",                   // tr_tr
        "Sprawdź dane logowania",                         // pl_pl
        "Check sign-in credentials",                      // en_us
    ];

    pub fn sign_in_to_a_minecraft_account_through_a_third_party_yggdrasil_auth_server_for_skin_sites_self_hosted_auth_servers_and_other_unofficial_account_systems()
    -> &'static str {
        pick(&TABLE_SIGN_IN_TO_A_MINECRAFT_ACCOUNT_THROUGH_A_THIRD_PARTY_YGGDRASIL_AUTH_SERVER_FOR_SKIN_SITES_SELF_HOSTED_AUTH_SERVERS_AND_OTHER_UNOFFICIAL_ACCOUNT_SYSTEMS, active())
    }

    pub fn sign_in_to_a_minecraft_account_through_a_third_party_yggdrasil_auth_server_for_skin_sites_self_hosted_auth_servers_and_other_unofficial_account_systems_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_SIGN_IN_TO_A_MINECRAFT_ACCOUNT_THROUGH_A_THIRD_PARTY_YGGDRASIL_AUTH_SERVER_FOR_SKIN_SITES_SELF_HOSTED_AUTH_SERVERS_AND_OTHER_UNOFFICIAL_ACCOUNT_SYSTEMS, lang)
    }

    static TABLE_SIGN_IN_TO_A_MINECRAFT_ACCOUNT_THROUGH_A_THIRD_PARTY_YGGDRASIL_AUTH_SERVER_FOR_SKIN_SITES_SELF_HOSTED_AUTH_SERVERS_AND_OTHER_UNOFFICIAL_ACCOUNT_SYSTEMS: [&str; Lang::COUNT] = [
        "使用第三方 Yggdrasil 认证服务器登录 Minecraft 帐户，适用于皮肤站、自建认证服务器等非官方帐户系统。", // zh_cn
        "使用第三方 Yggdrasil 認證伺服器登入 Minecraft 帳號，適用於外觀站、自架認證伺服器等非官方帳號系統。", // zh_tw
        "サードパーティの Yggdrasil 認証サーバーで Minecraft アカウントにサインインします。スキンサイトや自前の認証サーバーなど、非公式のアカウントシステム向けです。", // ja_jp
        "서드파티 Yggdrasil 인증 서버로 Minecraft 계정에 로그인합니다. 스킨 사이트나 자체 인증 서버 같은 비공식 계정 시스템에 사용하세요.", // ko_kr
        "Melde dich über einen Yggdrasil-Auth-Server eines Drittanbieters bei einem Minecraft-Konto an – für Skin-Seiten, selbst gehostete Auth-Server und andere inoffizielle Kontosysteme.", // de_de
        "Connectez-vous à un compte Minecraft via un serveur d'authentification Yggdrasil tiers — pour les sites de skins, les serveurs auto-hébergés et les autres systèmes de comptes non officiels.", // fr_fr
        "Inicia sesión en una cuenta de Minecraft mediante un servidor de autenticación Yggdrasil de terceros: para sitios de skins, servidores propios y otros sistemas de cuentas no oficiales.", // es_es
        "Entre em uma conta do Minecraft por um servidor de autenticação Yggdrasil de terceiros — para sites de skins, servidores próprios e outros sistemas de contas não oficiais.", // pt_br
        "Вход в аккаунт Minecraft через сторонний сервер авторизации Yggdrasil — для сайтов скинов, собственных серверов авторизации и других неофициальных систем.", // ru_ru
        "Üçüncü taraf bir Yggdrasil kimlik doğrulama sunucusu üzerinden Minecraft hesabına giriş yapın — skin siteleri, kendi sunucularınız ve diğer resmî olmayan hesap sistemleri için.", // tr_tr
        "Zaloguj się do konta Minecraft przez zewnętrzny serwer uwierzytelniania Yggdrasil — dla stron ze skórkami, własnych serwerów i innych nieoficjalnych systemów kont.", // pl_pl
        "Sign in to a Minecraft account through a third-party Yggdrasil auth server — for skin sites, self-hosted auth servers and other unofficial account systems.", // en_us
    ];

    pub fn this_account_has_more_than_one_profile_choose_the_ones_to_add() -> &'static str {
        pick(
            &TABLE_THIS_ACCOUNT_HAS_MORE_THAN_ONE_PROFILE_CHOOSE_THE_ONES_TO_ADD,
            active(),
        )
    }

    pub fn this_account_has_more_than_one_profile_choose_the_ones_to_add_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_THIS_ACCOUNT_HAS_MORE_THAN_ONE_PROFILE_CHOOSE_THE_ONES_TO_ADD,
            lang,
        )
    }

    static TABLE_THIS_ACCOUNT_HAS_MORE_THAN_ONE_PROFILE_CHOOSE_THE_ONES_TO_ADD: [&str;
        Lang::COUNT] = [
        "该帐户拥有多个角色，请选择要添加的角色", // zh_cn
        "該帳號擁有多個角色，請選擇要新增的角色", // zh_tw
        "このアカウントには複数のプロファイルがあります。追加するものを選択してください", // ja_jp
        "이 계정에는 프로필이 여러 개 있습니다. 추가할 프로필을 선택하세요", // ko_kr
        "Dieses Konto hat mehrere Profile – wähle die aus, die hinzugefügt werden sollen", // de_de
        "Ce compte possède plusieurs profils — choisissez ceux à ajouter", // fr_fr
        "Esta cuenta tiene varios perfiles: elige los que quieras añadir", // es_es
        "Esta conta tem mais de um perfil — escolha quais adicionar", // pt_br
        "У этого аккаунта несколько профилей — выберите, какие добавить", // ru_ru
        "Bu hesapta birden fazla profil var — eklenecekleri seçin", // tr_tr
        "To konto ma więcej niż jeden profil — wybierz te do dodania", // pl_pl
        "This account has more than one profile — choose the ones to add", // en_us
    ];

    pub fn this_account_has_no_game_profile() -> &'static str {
        pick(&TABLE_THIS_ACCOUNT_HAS_NO_GAME_PROFILE, active())
    }

    pub fn this_account_has_no_game_profile_in(lang: Lang) -> &'static str {
        pick(&TABLE_THIS_ACCOUNT_HAS_NO_GAME_PROFILE, lang)
    }

    static TABLE_THIS_ACCOUNT_HAS_NO_GAME_PROFILE: [&str; Lang::COUNT] = [
        "该帐户没有任何游戏角色",                           // zh_cn
        "該帳號沒有任何遊戲角色",                           // zh_tw
        "このアカウントにはゲームプロファイルがありません", // ja_jp
        "이 계정에는 게임 프로필이 없습니다",               // ko_kr
        "Dieses Konto hat kein Spielprofil",                // de_de
        "Ce compte n'a aucun profil de jeu",                // fr_fr
        "Esta cuenta no tiene ningún perfil de juego",      // es_es
        "Esta conta não tem nenhum perfil de jogo",         // pt_br
        "У этого аккаунта нет игрового профиля",            // ru_ru
        "Bu hesapta hiç oyun profili yok",                  // tr_tr
        "To konto nie ma żadnego profilu gry",              // pl_pl
        "This account has no game profile",                 // en_us
    ];

    pub fn username() -> &'static str {
        pick(&TABLE_USERNAME, active())
    }

    pub fn username_in(lang: Lang) -> &'static str {
        pick(&TABLE_USERNAME, lang)
    }

    static TABLE_USERNAME: [&str; Lang::COUNT] = [
        "邮箱或角色名",                          // zh_cn
        "電子郵件或角色名",                      // zh_tw
        "メールアドレスまたはキャラクター名",    // ja_jp
        "이메일 또는 캐릭터 이름",               // ko_kr
        "E-Mail oder Profilname",                // de_de
        "E-mail ou nom de profil",               // fr_fr
        "Correo electrónico o nombre de perfil", // es_es
        "E-mail ou nome do perfil",              // pt_br
        "Эл. почта или имя персонажа",           // ru_ru
        "E-posta veya profil adı",               // tr_tr
        "E-mail lub nazwa profilu",              // pl_pl
        "Email or profile name",                 // en_us
    ];

    pub fn could_not_get_server_info() -> &'static str {
        pick(&TABLE_COULD_NOT_GET_SERVER_INFO, active())
    }

    pub fn could_not_get_server_info_in(lang: Lang) -> &'static str {
        pick(&TABLE_COULD_NOT_GET_SERVER_INFO, lang)
    }

    static TABLE_COULD_NOT_GET_SERVER_INFO: [&str; Lang::COUNT] = [
        "无法连接认证服务器：{}",                                     // zh_cn
        "無法連線至認證伺服器：{}",                                   // zh_tw
        "認証サーバーに接続できませんでした：{}",                     // ja_jp
        "인증 서버에 연결할 수 없습니다: {}",                         // ko_kr
        "Der Auth-Server konnte nicht erreicht werden: {}",           // de_de
        "Impossible de contacter le serveur d'authentification : {}", // fr_fr
        "No se pudo conectar con el servidor de autenticación: {}",   // es_es
        "Não foi possível conectar ao servidor de autenticação: {}",  // pt_br
        "Не удалось подключиться к серверу авторизации: {}",          // ru_ru
        "Kimlik doğrulama sunucusuna bağlanılamadı: {}",              // tr_tr
        "Nie można połączyć się z serwerem uwierzytelniania: {}",     // pl_pl
        "Could not reach the auth server: {}",                        // en_us
    ];

    pub fn continue_action() -> &'static str {
        pick(&TABLE_CONTINUE_ACTION, active())
    }

    pub fn continue_action_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONTINUE_ACTION, lang)
    }

    static TABLE_CONTINUE_ACTION: [&str; Lang::COUNT] = [
        "继续",       // zh_cn
        "繼續",       // zh_tw
        "続行",       // ja_jp
        "계속",       // ko_kr
        "Weiter",     // de_de
        "Continuer",  // fr_fr
        "Continuar",  // es_es
        "Continuar",  // pt_br
        "Продолжить", // ru_ru
        "Devam et",   // tr_tr
        "Kontynuuj",  // pl_pl
        "Continue",   // en_us
    ];

    pub fn verify_and_add_profile() -> &'static str {
        pick(&TABLE_VERIFY_AND_ADD_PROFILE, active())
    }

    pub fn verify_and_add_profile_in(lang: Lang) -> &'static str {
        pick(&TABLE_VERIFY_AND_ADD_PROFILE, lang)
    }

    static TABLE_VERIFY_AND_ADD_PROFILE: [&str; Lang::COUNT] = [
        "验证并添加档案",                // zh_cn
        "驗證並新增設定檔",              // zh_tw
        "検証してプロファイルを追加",    // ja_jp
        "확인 후 프로필 추가",           // ko_kr
        "Prüfen und Profil hinzufügen",  // de_de
        "Vérifier et ajouter le profil", // fr_fr
        "Verificar y añadir perfil",     // es_es
        "Verificar e adicionar perfil",  // pt_br
        "Проверить и добавить профиль",  // ru_ru
        "Doğrula ve profil ekle",        // tr_tr
        "Zweryfikuj i dodaj profil",     // pl_pl
        "Verify and add profile",        // en_us
    ];
}

/// AccountDetails strings.
pub mod account_details {
    use super::super::{Lang, active, pick};

    pub fn account_details() -> &'static str {
        pick(&TABLE_ACCOUNT_DETAILS, active())
    }

    pub fn account_details_in(lang: Lang) -> &'static str {
        pick(&TABLE_ACCOUNT_DETAILS, lang)
    }

    static TABLE_ACCOUNT_DETAILS: [&str; Lang::COUNT] = [
        "账户详情",              // zh_cn
        "帳戶詳情",              // zh_tw
        "アカウントの詳細",      // ja_jp
        "계정 세부정보",         // ko_kr
        "Kontodetails",          // de_de
        "Détails du compte",     // fr_fr
        "Detalles de la cuenta", // es_es
        "Detalhes da conta",     // pt_br
        "Данные аккаунта",       // ru_ru
        "Hesap ayrıntıları",     // tr_tr
        "Szczegóły konta",       // pl_pl
        "Account details",       // en_us
    ];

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

    pub fn clear_skin() -> &'static str {
        pick(&TABLE_CLEAR_SKIN, active())
    }

    pub fn clear_skin_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLEAR_SKIN, lang)
    }

    static TABLE_CLEAR_SKIN: [&str; Lang::COUNT] = [
        "清除皮肤",        // zh_cn
        "清除皮膚",        // zh_tw
        "スキンを消去",    // ja_jp
        "스킨 지우기",     // ko_kr
        "Skin löschen",    // de_de
        "Effacer le skin", // fr_fr
        "Borrar skin",     // es_es
        "Limpar skin",     // pt_br
        "Удалить скин",    // ru_ru
        "Skini temizle",   // tr_tr
        "Wyczyść skin",    // pl_pl
        "Clear skin",      // en_us
    ];

    pub fn delete_account() -> &'static str {
        pick(&TABLE_DELETE_ACCOUNT, active())
    }

    pub fn delete_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_DELETE_ACCOUNT, lang)
    }

    static TABLE_DELETE_ACCOUNT: [&str; Lang::COUNT] = [
        "删除档案",            // zh_cn
        "刪除檔案",            // zh_tw
        "アカウントを削除",    // ja_jp
        "계정 삭제",           // ko_kr
        "Konto löschen",       // de_de
        "Supprimer le compte", // fr_fr
        "Eliminar cuenta",     // es_es
        "Excluir conta",       // pt_br
        "Удалить аккаунт",     // ru_ru
        "Hesabı sil",          // tr_tr
        "Usuń konto",          // pl_pl
        "Delete account",      // en_us
    ];

    pub fn delete_from_conic_launcher() -> &'static str {
        pick(&TABLE_DELETE_FROM_CONIC_LAUNCHER, active())
    }

    pub fn delete_from_conic_launcher_in(lang: Lang) -> &'static str {
        pick(&TABLE_DELETE_FROM_CONIC_LAUNCHER, lang)
    }

    static TABLE_DELETE_FROM_CONIC_LAUNCHER: [&str; Lang::COUNT] = [
        "从 Conic Launcher 中删除档案", // zh_cn
        "從 Conic Launcher 中刪除檔案", // zh_tw
        "Conic Launcher から削除",      // ja_jp
        "Conic Launcher에서 삭제",      // ko_kr
        "Aus Conic Launcher löschen",   // de_de
        "Supprimer de Conic Launcher",  // fr_fr
        "Eliminar de Conic Launcher",   // es_es
        "Excluir do Conic Launcher",    // pt_br
        "Удалить из Conic Launcher",    // ru_ru
        "Conic Launcher'dan sil",       // tr_tr
        "Usuń z Conic Launcher",        // pl_pl
        "Delete from Conic Launcher",   // en_us
    ];

    pub fn fri() -> &'static str {
        pick(&TABLE_FRI, active())
    }

    pub fn fri_in(lang: Lang) -> &'static str {
        pick(&TABLE_FRI, lang)
    }

    static TABLE_FRI: [&str; Lang::COUNT] = [
        "周五", // zh_cn
        "週五", // zh_tw
        "金",   // ja_jp
        "금",   // ko_kr
        "Fr",   // de_de
        "Ven",  // fr_fr
        "Vie",  // es_es
        "Sex",  // pt_br
        "Пт",   // ru_ru
        "Cum",  // tr_tr
        "Pt",   // pl_pl
        "Fri",  // en_us
    ];

    pub fn launch_activity() -> &'static str {
        pick(&TABLE_LAUNCH_ACTIVITY, active())
    }

    pub fn launch_activity_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAUNCH_ACTIVITY, lang)
    }

    static TABLE_LAUNCH_ACTIVITY: [&str; Lang::COUNT] = [
        "启动统计",                   // zh_cn
        "啟動統計",                   // zh_tw
        "起動アクティビティ",         // ja_jp
        "실행 활동",                  // ko_kr
        "Startaktivität",             // de_de
        "Activité de lancement",      // fr_fr
        "Actividad de inicio",        // es_es
        "Atividade de inicialização", // pt_br
        "Активность запусков",        // ru_ru
        "Başlatma etkinliği",         // tr_tr
        "Aktywność uruchomień",       // pl_pl
        "Launch activity",            // en_us
    ];

    pub fn launched_this_account_times_in_the_past_year() -> &'static str {
        pick(
            &TABLE_LAUNCHED_THIS_ACCOUNT_TIMES_IN_THE_PAST_YEAR,
            active(),
        )
    }

    pub fn launched_this_account_times_in_the_past_year_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAUNCHED_THIS_ACCOUNT_TIMES_IN_THE_PAST_YEAR, lang)
    }

    static TABLE_LAUNCHED_THIS_ACCOUNT_TIMES_IN_THE_PAST_YEAR: [&str; Lang::COUNT] = [
        "过去一年使用此账户启动 {} 次游戏",                    // zh_cn
        "過去一年使用此帳戶啟動 {} 次遊戲",                    // zh_tw
        "過去1年間にこのアカウントで{}回起動しました",         // ja_jp
        "지난 1년간 이 계정으로 {}회 실행했습니다",            // ko_kr
        "Dieses Konto wurde im letzten Jahr {} Mal gestartet", // de_de
        "Ce compte a été utilisé {} fois cette année",         // fr_fr
        "Esta cuenta se usó {} veces el último año",           // es_es
        "Esta conta foi usada {} vezes no último ano",         // pt_br
        "Этот аккаунт запускался {} раз за год",               // ru_ru
        "Bu hesap son bir yılda {} kez başlatıldı",            // tr_tr
        "To konto uruchomiono {} razy w ciągu roku",           // pl_pl
        "Launched this account {} times in the past year",     // en_us
    ];

    pub fn less() -> &'static str {
        pick(&TABLE_LESS, active())
    }

    pub fn less_in(lang: Lang) -> &'static str {
        pick(&TABLE_LESS, lang)
    }

    static TABLE_LESS: [&str; Lang::COUNT] = [
        "少",      // zh_cn
        "少",      // zh_tw
        "少",      // ja_jp
        "적음",    // ko_kr
        "Weniger", // de_de
        "Moins",   // fr_fr
        "Menos",   // es_es
        "Menos",   // pt_br
        "Меньше",  // ru_ru
        "Az",      // tr_tr
        "Mniej",   // pl_pl
        "Less",    // en_us
    ];

    pub fn microsoft_auth_service() -> &'static str {
        pick(&TABLE_MICROSOFT_AUTH_SERVICE, active())
    }

    pub fn microsoft_auth_service_in(lang: Lang) -> &'static str {
        pick(&TABLE_MICROSOFT_AUTH_SERVICE, lang)
    }

    static TABLE_MICROSOFT_AUTH_SERVICE: [&str; Lang::COUNT] = [
        "微软（认证服务）",                       // zh_cn
        "微軟（認證服務）",                       // zh_tw
        "Microsoft（認証サービス）",              // ja_jp
        "Microsoft(인증 서비스)",                 // ko_kr
        "Microsoft (Authentifizierungsdienst)",   // de_de
        "Microsoft (service d'authentification)", // fr_fr
        "Microsoft (servicio de autenticación)",  // es_es
        "Microsoft (serviço de autenticação)",    // pt_br
        "Microsoft (служба аутентификации)",      // ru_ru
        "Microsoft (kimlik doğrulama hizmeti)",   // tr_tr
        "Microsoft (usługa uwierzytelniania)",    // pl_pl
        "Microsoft (auth service)",               // en_us
    ];

    pub fn mon() -> &'static str {
        pick(&TABLE_MON, active())
    }

    pub fn mon_in(lang: Lang) -> &'static str {
        pick(&TABLE_MON, lang)
    }

    static TABLE_MON: [&str; Lang::COUNT] = [
        "周一", // zh_cn
        "週一", // zh_tw
        "月",   // ja_jp
        "월",   // ko_kr
        "Mo",   // de_de
        "Lun",  // fr_fr
        "Lun",  // es_es
        "Seg",  // pt_br
        "Пн",   // ru_ru
        "Pzt",  // tr_tr
        "Pon",  // pl_pl
        "Mon",  // en_us
    ];

    pub fn more() -> &'static str {
        pick(&TABLE_MORE, active())
    }

    pub fn more_in(lang: Lang) -> &'static str {
        pick(&TABLE_MORE, lang)
    }

    static TABLE_MORE: [&str; Lang::COUNT] = [
        "多",     // zh_cn
        "多",     // zh_tw
        "多",     // ja_jp
        "많음",   // ko_kr
        "Mehr",   // de_de
        "Plus",   // fr_fr
        "Más",    // es_es
        "Mais",   // pt_br
        "Больше", // ru_ru
        "Çok",    // tr_tr
        "Więcej", // pl_pl
        "More",   // en_us
    ];

    pub fn never() -> &'static str {
        pick(&TABLE_NEVER, active())
    }

    pub fn never_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEVER, lang)
    }

    static TABLE_NEVER: [&str; Lang::COUNT] = [
        "从未",    // zh_cn
        "從未",    // zh_tw
        "なし",    // ja_jp
        "없음",    // ko_kr
        "Nie",     // de_de
        "Jamais",  // fr_fr
        "Nunca",   // es_es
        "Nunca",   // pt_br
        "Никогда", // ru_ru
        "Asla",    // tr_tr
        "Nigdy",   // pl_pl
        "Never",   // en_us
    ];

    pub fn no_account_selected() -> &'static str {
        pick(&TABLE_NO_ACCOUNT_SELECTED, active())
    }

    pub fn no_account_selected_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_ACCOUNT_SELECTED, lang)
    }

    static TABLE_NO_ACCOUNT_SELECTED: [&str; Lang::COUNT] = [
        "未选择账户",                     // zh_cn
        "未選擇帳戶",                     // zh_tw
        "アカウントが選択されていません", // ja_jp
        "선택된 계정 없음",               // ko_kr
        "Kein Konto ausgewählt",          // de_de
        "Aucun compte sélectionné",       // fr_fr
        "Ninguna cuenta seleccionada",    // es_es
        "Nenhuma conta selecionada",      // pt_br
        "Аккаунт не выбран",              // ru_ru
        "Hesap seçilmedi",                // tr_tr
        "Nie wybrano konta",              // pl_pl
        "No account selected",            // en_us
    ];

    pub fn no_auth_service_offline_account() -> &'static str {
        pick(&TABLE_NO_AUTH_SERVICE_OFFLINE_ACCOUNT, active())
    }

    pub fn no_auth_service_offline_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_AUTH_SERVICE_OFFLINE_ACCOUNT, lang)
    }

    static TABLE_NO_AUTH_SERVICE_OFFLINE_ACCOUNT: [&str; Lang::COUNT] = [
        "无认证服务（离线帐户）",                               // zh_cn
        "無認證服務（離線帳戶）",                               // zh_tw
        "認証サービスなし（オフラインアカウント）",             // ja_jp
        "인증 서비스 없음(오프라인 계정)",                      // ko_kr
        "Kein Authentifizierungsdienst (Offline-Konto)",        // de_de
        "Aucun service d'authentification (compte hors ligne)", // fr_fr
        "Sin servicio de autenticación (cuenta sin conexión)",  // es_es
        "Sem serviço de autenticação (conta offline)",          // pt_br
        "Нет службы аутентификации (офлайн-аккаунт)",           // ru_ru
        "Kimlik doğrulama hizmeti yok (çevrimdışı hesap)",      // tr_tr
        "Brak usługi uwierzytelniania (konto offline)",         // pl_pl
        "No auth service (offline account)",                    // en_us
    ];

    pub fn no_capes_available() -> &'static str {
        pick(&TABLE_NO_CAPES_AVAILABLE, active())
    }

    pub fn no_capes_available_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_CAPES_AVAILABLE, lang)
    }

    static TABLE_NO_CAPES_AVAILABLE: [&str; Lang::COUNT] = [
        "没有可用的披风",               // zh_cn
        "沒有可用的披風",               // zh_tw
        "利用できるケープがありません", // ja_jp
        "사용 가능한 망토가 없습니다",  // ko_kr
        "Keine Umhänge verfügbar",      // de_de
        "Aucune cape disponible",       // fr_fr
        "No hay capas disponibles",     // es_es
        "Nenhuma capa disponível",      // pt_br
        "Доступных плащей нет",         // ru_ru
        "Kullanılabilir pelerin yok",   // tr_tr
        "Brak dostępnych peleryn",      // pl_pl
        "No capes available",           // en_us
    ];

    pub fn no_launches_recorded_yet() -> &'static str {
        pick(&TABLE_NO_LAUNCHES_RECORDED_YET, active())
    }

    pub fn no_launches_recorded_yet_in(lang: Lang) -> &'static str {
        pick(&TABLE_NO_LAUNCHES_RECORDED_YET, lang)
    }

    static TABLE_NO_LAUNCHES_RECORDED_YET: [&str; Lang::COUNT] = [
        "暂无启动记录",                     // zh_cn
        "暫無啟動記錄",                     // zh_tw
        "起動記録はまだありません",         // ja_jp
        "아직 실행 기록이 없습니다",        // ko_kr
        "Noch keine Startvorgänge",         // de_de
        "Aucun lancement enregistré",       // fr_fr
        "Aún no hay lanzamientos",          // es_es
        "Nenhum lançamento registrado",     // pt_br
        "Запусков пока нет",                // ru_ru
        "Henüz başlatma kaydı yok",         // tr_tr
        "Brak zarejestrowanych uruchomień", // pl_pl
        "No launches recorded yet",         // en_us
    ];

    pub fn recent_activity() -> &'static str {
        pick(&TABLE_RECENT_ACTIVITY, active())
    }

    pub fn recent_activity_in(lang: Lang) -> &'static str {
        pick(&TABLE_RECENT_ACTIVITY, lang)
    }

    static TABLE_RECENT_ACTIVITY: [&str; Lang::COUNT] = [
        "最近活动",             // zh_cn
        "最近活動",             // zh_tw
        "最近のアクティビティ", // ja_jp
        "최근 활동",            // ko_kr
        "Letzte Aktivität",     // de_de
        "Activité récente",     // fr_fr
        "Actividad reciente",   // es_es
        "Atividade recente",    // pt_br
        "Последняя активность", // ru_ru
        "Son etkinlik",         // tr_tr
        "Ostatnia aktywność",   // pl_pl
        "Recent activity",      // en_us
    ];

    pub fn restart_minecraft_after_changing_your_skin_to_see_it_in_game() -> &'static str {
        pick(
            &TABLE_RESTART_MINECRAFT_AFTER_CHANGING_YOUR_SKIN_TO_SEE_IT_IN_GAME,
            active(),
        )
    }

    pub fn restart_minecraft_after_changing_your_skin_to_see_it_in_game_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_RESTART_MINECRAFT_AFTER_CHANGING_YOUR_SKIN_TO_SEE_IT_IN_GAME,
            lang,
        )
    }

    static TABLE_RESTART_MINECRAFT_AFTER_CHANGING_YOUR_SKIN_TO_SEE_IT_IN_GAME: [&str; Lang::COUNT] = [
        "更换皮肤后，请重启 Minecraft 以便在游戏中看到新皮肤", // zh_cn
        "更換皮膚後，請重啟 Minecraft 以便在遊戲中看到新皮膚", // zh_tw
        "スキン変更後、ゲームに反映するには Minecraft を再起動してください", // ja_jp
        "스킨을 변경한 후 게임에서 보려면 Minecraft를 다시 시작하세요", // ko_kr
        "Starte Minecraft nach dem Skinwechsel neu, um ihn im Spiel zu sehen", // de_de
        "Redémarrez Minecraft après avoir changé de skin pour le voir en jeu", // fr_fr
        "Reinicia Minecraft tras cambiar tu skin para verla en el juego", // es_es
        "Reinicie o Minecraft após trocar o skin para vê-lo no jogo", // pt_br
        "Перезапустите Minecraft после смены скина, чтобы увидеть его в игре", // ru_ru
        "Skini değiştirdikten sonra oyunda görmek için Minecraft'ı yeniden başlatın", // tr_tr
        "Uruchom ponownie Minecraft po zmianie skina, aby zobaczyć go w grze", // pl_pl
        "Restart Minecraft after changing your skin to see it in game", // en_us
    ];

    pub fn save_my_minecraft_character_skin() -> &'static str {
        pick(&TABLE_SAVE_MY_MINECRAFT_CHARACTER_SKIN, active())
    }

    pub fn save_my_minecraft_character_skin_in(lang: Lang) -> &'static str {
        pick(&TABLE_SAVE_MY_MINECRAFT_CHARACTER_SKIN, lang)
    }

    static TABLE_SAVE_MY_MINECRAFT_CHARACTER_SKIN: [&str; Lang::COUNT] = [
        "保存我的 Minecraft 角色皮肤",          // zh_cn
        "儲存我的 Minecraft 角色皮膚",          // zh_tw
        "Minecraft キャラクターのスキンを保存", // ja_jp
        "내 Minecraft 캐릭터 스킨 저장",        // ko_kr
        "Meinen Minecraft-Skin speichern",      // de_de
        "Enregistrer mon skin Minecraft",       // fr_fr
        "Guardar mi skin de Minecraft",         // es_es
        "Salvar meu skin do Minecraft",         // pt_br
        "Сохранить скин персонажа Minecraft",   // ru_ru
        "Minecraft karakter skinimi kaydet",    // tr_tr
        "Zapisz skina postaci Minecraft",       // pl_pl
        "Save my Minecraft character skin",     // en_us
    ];

    pub fn select_cape() -> &'static str {
        pick(&TABLE_SELECT_CAPE, active())
    }

    pub fn select_cape_in(lang: Lang) -> &'static str {
        pick(&TABLE_SELECT_CAPE, lang)
    }

    static TABLE_SELECT_CAPE: [&str; Lang::COUNT] = [
        "选择披风",         // zh_cn
        "選擇披風",         // zh_tw
        "ケープを選択",     // ja_jp
        "망토 선택",        // ko_kr
        "Umhang auswählen", // de_de
        "Choisir la cape",  // fr_fr
        "Elegir capa",      // es_es
        "Escolher capa",    // pt_br
        "Выбрать плащ",     // ru_ru
        "Pelerin seç",      // tr_tr
        "Wybierz pelerynę", // pl_pl
        "Select cape",      // en_us
    ];

    pub fn set_offline_skin() -> &'static str {
        pick(&TABLE_SET_OFFLINE_SKIN, active())
    }

    pub fn set_offline_skin_in(lang: Lang) -> &'static str {
        pick(&TABLE_SET_OFFLINE_SKIN, lang)
    }

    static TABLE_SET_OFFLINE_SKIN: [&str; Lang::COUNT] = [
        "设置离线皮肤",                 // zh_cn
        "設定離線皮膚",                 // zh_tw
        "オフラインスキンを設定",       // ja_jp
        "오프라인 스킨 설정",           // ko_kr
        "Offline-Skin festlegen",       // de_de
        "Définir un skin hors ligne",   // fr_fr
        "Establecer skin sin conexión", // es_es
        "Definir skin offline",         // pt_br
        "Задать офлайн-скин",           // ru_ru
        "Çevrimdışı skin ayarla",       // tr_tr
        "Ustaw skin offline",           // pl_pl
        "Set offline skin",             // en_us
    ];

    pub fn skin_and_cape() -> &'static str {
        pick(&TABLE_SKIN_AND_CAPE, active())
    }

    pub fn skin_and_cape_in(lang: Lang) -> &'static str {
        pick(&TABLE_SKIN_AND_CAPE, lang)
    }

    static TABLE_SKIN_AND_CAPE: [&str; Lang::COUNT] = [
        "皮肤与披风",      // zh_cn
        "皮膚與披風",      // zh_tw
        "スキンとケープ",  // ja_jp
        "스킨 및 망토",    // ko_kr
        "Skin und Umhang", // de_de
        "Skin et cape",    // fr_fr
        "Skin y capa",     // es_es
        "Skin e capa",     // pt_br
        "Скин и плащ",     // ru_ru
        "Skin ve pelerin", // tr_tr
        "Skin i peleryna", // pl_pl
        "Skin and cape",   // en_us
    ];

    pub fn wed() -> &'static str {
        pick(&TABLE_WED, active())
    }

    pub fn wed_in(lang: Lang) -> &'static str {
        pick(&TABLE_WED, lang)
    }

    static TABLE_WED: [&str; Lang::COUNT] = [
        "周三", // zh_cn
        "週三", // zh_tw
        "水",   // ja_jp
        "수",   // ko_kr
        "Mi",   // de_de
        "Mer",  // fr_fr
        "Mié",  // es_es
        "Qua",  // pt_br
        "Ср",   // ru_ru
        "Çar",  // tr_tr
        "Śr",   // pl_pl
        "Wed",  // en_us
    ];

    pub fn launched() -> &'static str {
        pick(&TABLE_LAUNCHED, active())
    }

    pub fn launched_in(lang: Lang) -> &'static str {
        pick(&TABLE_LAUNCHED, lang)
    }

    static TABLE_LAUNCHED: [&str; Lang::COUNT] = [
        "启动了",    // zh_cn
        "啟動了",    // zh_tw
        "起動",      // ja_jp
        "실행",      // ko_kr
        "startete",  // de_de
        "a lancé",   // fr_fr
        "inició",    // es_es
        "iniciou",   // pt_br
        "запустил",  // ru_ru
        "başlattı",  // tr_tr
        "uruchomił", // pl_pl
        "launched",  // en_us
    ];

    pub fn third_party_yggdrasil() -> &'static str {
        pick(&TABLE_THIRD_PARTY_YGGDRASIL, active())
    }

    pub fn third_party_yggdrasil_in(lang: Lang) -> &'static str {
        pick(&TABLE_THIRD_PARTY_YGGDRASIL, lang)
    }

    static TABLE_THIRD_PARTY_YGGDRASIL: [&str; Lang::COUNT] = [
        "{}（第三方 Yggdrasil）",         // zh_cn
        "{}（第三方 Yggdrasil）",         // zh_tw
        "{}（サードパーティ Yggdrasil）", // ja_jp
        "{}(서드파티 Yggdrasil)",         // ko_kr
        "{} (Drittanbieter-Yggdrasil)",   // de_de
        "{} (Yggdrasil tiers)",           // fr_fr
        "{} (Yggdrasil de terceros)",     // es_es
        "{} (Yggdrasil de terceiros)",    // pt_br
        "{} (сторонний Yggdrasil)",       // ru_ru
        "{} (üçüncü taraf Yggdrasil)",    // tr_tr
        "{} (Yggdrasil innej firmy)",     // pl_pl
        "{} (third-party Yggdrasil)",     // en_us
    ];

    pub fn month_suffix() -> &'static str {
        pick(&TABLE_MONTH_SUFFIX, active())
    }

    pub fn month_suffix_in(lang: Lang) -> &'static str {
        pick(&TABLE_MONTH_SUFFIX, lang)
    }

    static TABLE_MONTH_SUFFIX: [&str; Lang::COUNT] = [
        "{}月", // zh_cn
        "{}月", // zh_tw
        "{}月", // ja_jp
        "{}월", // ko_kr
        "{}",   // de_de
        "{}",   // fr_fr
        "{}",   // es_es
        "{}",   // pt_br
        "{}",   // ru_ru
        "{}",   // tr_tr
        "{}",   // pl_pl
        "{}",   // en_us
    ];
}

/// AccountSummary strings.
pub mod account_summary {
    use super::super::{Lang, active, pick};

    pub fn account_details() -> &'static str {
        pick(&TABLE_ACCOUNT_DETAILS, active())
    }

    pub fn account_details_in(lang: Lang) -> &'static str {
        pick(&TABLE_ACCOUNT_DETAILS, lang)
    }

    static TABLE_ACCOUNT_DETAILS: [&str; Lang::COUNT] = [
        "账户详情",              // zh_cn
        "帳戶詳情",              // zh_tw
        "アカウントの詳細",      // ja_jp
        "계정 세부정보",         // ko_kr
        "Kontodetails",          // de_de
        "Détails du compte",     // fr_fr
        "Detalles de la cuenta", // es_es
        "Detalhes da conta",     // pt_br
        "Данные аккаунта",       // ru_ru
        "Hesap ayrıntıları",     // tr_tr
        "Szczegóły konta",       // pl_pl
        "Account details",       // en_us
    ];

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

    pub fn microsoft_account() -> &'static str {
        pick(&TABLE_MICROSOFT_ACCOUNT, active())
    }

    pub fn microsoft_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_MICROSOFT_ACCOUNT, lang)
    }

    static TABLE_MICROSOFT_ACCOUNT: [&str; Lang::COUNT] = [
        "Microsoft", // zh_cn
        "Microsoft", // zh_tw
        "Microsoft", // ja_jp
        "Microsoft", // ko_kr
        "Microsoft", // de_de
        "Microsoft", // fr_fr
        "Microsoft", // es_es
        "Microsoft", // pt_br
        "Microsoft", // ru_ru
        "Microsoft", // tr_tr
        "Microsoft", // pl_pl
        "Microsoft", // en_us
    ];

    pub fn never_refreshed() -> &'static str {
        pick(&TABLE_NEVER_REFRESHED, active())
    }

    pub fn never_refreshed_in(lang: Lang) -> &'static str {
        pick(&TABLE_NEVER_REFRESHED, lang)
    }

    static TABLE_NEVER_REFRESHED: [&str; Lang::COUNT] = [
        "尚未刷新",             // zh_cn
        "尚未重新整理",         // zh_tw
        "未更新",               // ja_jp
        "갱신된 적 없음",       // ko_kr
        "Nie erneuert",         // de_de
        "Jamais actualisé",     // fr_fr
        "Nunca actualizado",    // es_es
        "Nunca atualizado",     // pt_br
        "Не обновлялось",       // ru_ru
        "Hiç yenilenmedi",      // tr_tr
        "Nigdy nie odświeżono", // pl_pl
        "Never refreshed",      // en_us
    ];

    pub fn offline_account() -> &'static str {
        pick(&TABLE_OFFLINE_ACCOUNT, active())
    }

    pub fn offline_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_OFFLINE_ACCOUNT, lang)
    }

    static TABLE_OFFLINE_ACCOUNT: [&str; Lang::COUNT] = [
        "离线",         // zh_cn
        "離線",         // zh_tw
        "オフライン",   // ja_jp
        "오프라인",     // ko_kr
        "Offline",      // de_de
        "Hors ligne",   // fr_fr
        "Sin conexión", // es_es
        "Offline",      // pt_br
        "Офлайн",       // ru_ru
        "Çevrimdışı",   // tr_tr
        "Offline",      // pl_pl
        "Offline",      // en_us
    ];

    pub fn other_accounts() -> &'static str {
        pick(&TABLE_OTHER_ACCOUNTS, active())
    }

    pub fn other_accounts_in(lang: Lang) -> &'static str {
        pick(&TABLE_OTHER_ACCOUNTS, lang)
    }

    static TABLE_OTHER_ACCOUNTS: [&str; Lang::COUNT] = [
        "其他账户",        // zh_cn
        "其他帳戶",        // zh_tw
        "他のアカウント",  // ja_jp
        "다른 계정",       // ko_kr
        "Weitere Konten",  // de_de
        "Autres comptes",  // fr_fr
        "Otras cuentas",   // es_es
        "Outras contas",   // pt_br
        "Другие аккаунты", // ru_ru
        "Diğer hesaplar",  // tr_tr
        "Inne konta",      // pl_pl
        "Other accounts",  // en_us
    ];

    pub fn refreshed() -> &'static str {
        pick(&TABLE_REFRESHED, active())
    }

    pub fn refreshed_in(lang: Lang) -> &'static str {
        pick(&TABLE_REFRESHED, lang)
    }

    static TABLE_REFRESHED: [&str; Lang::COUNT] = [
        "已于 {} 刷新",           // zh_cn
        "已於 {} 重新整理",       // zh_tw
        "{} に更新",              // ja_jp
        "{}에 갱신됨",            // ko_kr
        "Erneuert am {}",         // de_de
        "Actualisé le {}",        // fr_fr
        "Actualizado el {}",      // es_es
        "Atualizado em {}",       // pt_br
        "Обновлено {}",           // ru_ru
        "{} tarihinde yenilendi", // tr_tr
        "Odświeżono {}",          // pl_pl
        "Refreshed {}",           // en_us
    ];

    pub fn yggdrasil_account() -> &'static str {
        pick(&TABLE_YGGDRASIL_ACCOUNT, active())
    }

    pub fn yggdrasil_account_in(lang: Lang) -> &'static str {
        pick(&TABLE_YGGDRASIL_ACCOUNT, lang)
    }

    static TABLE_YGGDRASIL_ACCOUNT: [&str; Lang::COUNT] = [
        "Yggdrasil", // zh_cn
        "Yggdrasil", // zh_tw
        "Yggdrasil", // ja_jp
        "Yggdrasil", // ko_kr
        "Yggdrasil", // de_de
        "Yggdrasil", // fr_fr
        "Yggdrasil", // es_es
        "Yggdrasil", // pt_br
        "Yggdrasil", // ru_ru
        "Yggdrasil", // tr_tr
        "Yggdrasil", // pl_pl
        "Yggdrasil", // en_us
    ];
}
