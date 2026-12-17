// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The Conic Nexus multiplayer dialog

/// Multiplayer strings.
pub mod multiplayer {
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
        "Volver", // es_es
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

    pub fn close_connection() -> &'static str {
        pick(&TABLE_CLOSE_CONNECTION, active())
    }

    pub fn close_connection_in(lang: Lang) -> &'static str {
        pick(&TABLE_CLOSE_CONNECTION, lang)
    }

    static TABLE_CLOSE_CONNECTION: [&str; Lang::COUNT] = [
        "关闭连接",             // zh_cn
        "關閉連線",             // zh_tw
        "接続を閉じる",         // ja_jp
        "연결 닫기",            // ko_kr
        "Verbindung schließen", // de_de
        "Fermer la connexion",  // fr_fr
        "Cerrar conexión",      // es_es
        "Fechar conexão",       // pt_br
        "Закрыть соединение",   // ru_ru
        "Bağlantıyı kapat",     // tr_tr
        "Zamknij połączenie",   // pl_pl
        "Close connection",     // en_us
    ];

    pub fn conic_nexus_cross_lan_multiplayer() -> &'static str {
        pick(&TABLE_CONIC_NEXUS_CROSS_LAN_MULTIPLAYER, active())
    }

    pub fn conic_nexus_cross_lan_multiplayer_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONIC_NEXUS_CROSS_LAN_MULTIPLAYER, lang)
    }

    static TABLE_CONIC_NEXUS_CROSS_LAN_MULTIPLAYER: [&str; Lang::COUNT] = [
        "Conic Nexus 跨局域网联机",                   // zh_cn
        "Conic Nexus 跨區域網路連線",                 // zh_tw
        "Conic Nexus クロス LAN マルチプレイ",        // ja_jp
        "Conic Nexus 크로스 LAN 멀티플레이",          // ko_kr
        "Conic Nexus Mehrspieler über LAN",           // de_de
        "Multijoueur Conic Nexus en réseau local",    // fr_fr
        "Multijugador de Conic Nexus en LAN",         // es_es
        "Multijogador em LAN do Conic Nexus",         // pt_br
        "Сетевая игра Conic Nexus по локальной сети", // ru_ru
        "Conic Nexus LAN üzerinden çok oyunculu",     // tr_tr
        "Gra wieloosobowa Conic Nexus w sieci LAN",   // pl_pl
        "Conic Nexus cross-LAN multiplayer",          // en_us
    ];

    pub fn conic_nexus_only_uses_p2p_connections_once_the_room_is_up_its_members_connect_to_each_other_directly_no_third_party_server_relays_your_traffic_how_well_it_works_depends_on_the_network_conditions_of_everyone_taking_part()
    -> &'static str {
        pick(&TABLE_CONIC_NEXUS_ONLY_USES_P2P_CONNECTIONS_ONCE_THE_ROOM_IS_UP_ITS_MEMBERS_CONNECT_TO_EACH_OTHER_DIRECTLY_NO_THIRD_PARTY_SERVER_RELAYS_YOUR_TRAFFIC_HOW_WELL_IT_WORKS_DEPENDS_ON_THE_NETWORK_CONDITIONS_OF_EVERYONE_TAKING_PART, active())
    }

    pub fn conic_nexus_only_uses_p2p_connections_once_the_room_is_up_its_members_connect_to_each_other_directly_no_third_party_server_relays_your_traffic_how_well_it_works_depends_on_the_network_conditions_of_everyone_taking_part_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_CONIC_NEXUS_ONLY_USES_P2P_CONNECTIONS_ONCE_THE_ROOM_IS_UP_ITS_MEMBERS_CONNECT_TO_EACH_OTHER_DIRECTLY_NO_THIRD_PARTY_SERVER_RELAYS_YOUR_TRAFFIC_HOW_WELL_IT_WORKS_DEPENDS_ON_THE_NETWORK_CONDITIONS_OF_EVERYONE_TAKING_PART, lang)
    }

    static TABLE_CONIC_NEXUS_ONLY_USES_P2P_CONNECTIONS_ONCE_THE_ROOM_IS_UP_ITS_MEMBERS_CONNECT_TO_EACH_OTHER_DIRECTLY_NO_THIRD_PARTY_SERVER_RELAYS_YOUR_TRAFFIC_HOW_WELL_IT_WORKS_DEPENDS_ON_THE_NETWORK_CONDITIONS_OF_EVERYONE_TAKING_PART: [&str; Lang::COUNT] = [
        "Conic Nexus 只使用 P2P 连接，联机成功后房间内用户之间将直接连接，不使用第三方服务器转发您的流量，联机体验取决于参与联机者的网络情况。", // zh_cn
        "Conic Nexus 僅使用 P2P 連線，連線成功後房間內的使用者之間會直接連線，不會使用第三方伺服器轉發您的流量，連線體驗取決於參與者的網路狀況。", // zh_tw
        "Conic Nexus は P2P 接続のみを使用します。接続に成功すると、ルーム内のユーザー同士が直接接続し、サードパーティのサーバーがあなたの通信を中継することはありません。接続の品質は参加者のネットワーク状況によって決まります。", // ja_jp
        "Conic Nexus는 P2P 연결만 사용합니다. 연결이 성공하면 방 안의 사용자끼리 직접 연결되며, 제3자 서버가 트래픽을 중계하지 않습니다. 연결 품질은 참여자의 네트워크 상황에 따라 달라집니다.", // ko_kr
        "Conic Nexus nutzt ausschließlich P2P-Verbindungen. Nach erfolgreichem Verbindungsaufbau sind die Nutzer im Raum direkt miteinander verbunden; kein Drittanbieter-Server leitet deinen Datenverkehr weiter. Wie gut es läuft, hängt von den Netzwerkbedingungen aller Beteiligten ab.", // de_de
        "Conic Nexus n'utilise que des connexions P2P. Une fois la connexion établie, les membres de la salle se connectent directement entre eux ; aucun serveur tiers ne relaie votre trafic. La qualité dépend des conditions réseau de tous les participants.", // fr_fr
        "Conic Nexus solo usa conexiones P2P. Una vez conectados, los usuarios de la sala se conectan directamente entre sí; ningún servidor de terceros retransmite tu tráfico. La calidad depende de las condiciones de red de todos los participantes.", // es_es
        "O Conic Nexus usa apenas conexões P2P. Depois de conectar, os usuários da sala se conectam diretamente entre si; nenhum servidor de terceiros retransmite seu tráfego. A qualidade depende das condições de rede de todos os participantes.", // pt_br
        "Conic Nexus использует только P2P-соединения. После подключения участники комнаты соединяются напрямую; сторонний сервер не перенаправляет ваш трафик. Качество зависит от состояния сети всех участников.", // ru_ru
        "Conic Nexus yalnızca P2P bağlantı kullanır. Bağlantı kurulduktan sonra odadaki kullanıcılar doğrudan birbirine bağlanır; hiçbir üçüncü taraf sunucu trafiğinizi iletmez. Kalite, tüm katılımcıların ağ durumuna bağlıdır.", // tr_tr
        "Conic Nexus używa wyłącznie połączeń P2P. Po połączeniu użytkownicy w pokoju łączą się bezpośrednio między sobą; żaden serwer zewnętrzny nie przekazuje Twojego ruchu. Jakość zależy od warunków sieciowych wszystkich uczestników.", // pl_pl
        "Conic Nexus only uses P2P connections. Once the room is up, its members connect to each other directly; no third-party server relays your traffic. How well it works depends on the network conditions of everyone taking part.", // en_us
    ];

    pub fn connection_problem() -> &'static str {
        pick(&TABLE_CONNECTION_PROBLEM, active())
    }

    pub fn connection_problem_in(lang: Lang) -> &'static str {
        pick(&TABLE_CONNECTION_PROBLEM, lang)
    }

    static TABLE_CONNECTION_PROBLEM: [&str; Lang::COUNT] = [
        "连接出现问题（{0}）：{1}",             // zh_cn
        "連線出現問題（{0}）：{1}",             // zh_tw
        "接続に問題が発生しました（{0}）：{1}", // ja_jp
        "연결에 문제가 발생했습니다({0}): {1}", // ko_kr
        "Verbindungsproblem ({0}): {1}",        // de_de
        "Problème de connexion ({0}) : {1}",    // fr_fr
        "Problema de conexión ({0}): {1}",      // es_es
        "Problema de conexão ({0}): {1}",       // pt_br
        "Проблема с подключением ({0}): {1}",   // ru_ru
        "Bağlantı sorunu ({0}): {1}",           // tr_tr
        "Problem z połączeniem ({0}): {1}",     // pl_pl
        "Connection problem ({}): {}",          // en_us
    ];

    pub fn copied() -> &'static str {
        pick(&TABLE_COPIED, active())
    }

    pub fn copied_in(lang: Lang) -> &'static str {
        pick(&TABLE_COPIED, lang)
    }

    static TABLE_COPIED: [&str; Lang::COUNT] = [
        "已复制！",         // zh_cn
        "已複製！",         // zh_tw
        "コピーしました！", // ja_jp
        "복사했습니다!",    // ko_kr
        "Kopiert!",         // de_de
        "Copié !",          // fr_fr
        "¡Copiado!",        // es_es
        "Copiado!",         // pt_br
        "Скопировано!",     // ru_ru
        "Kopyalandı!",      // tr_tr
        "Skopiowano!",      // pl_pl
        "Copied!",          // en_us
    ];

    pub fn create_a_group() -> &'static str {
        pick(&TABLE_CREATE_A_GROUP, active())
    }

    pub fn create_a_group_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATE_A_GROUP, lang)
    }

    static TABLE_CREATE_A_GROUP: [&str; Lang::COUNT] = [
        "创建小组",         // zh_cn
        "建立小組",         // zh_tw
        "グループを作成",   // ja_jp
        "그룹 만들기",      // ko_kr
        "Gruppe erstellen", // de_de
        "Créer un groupe",  // fr_fr
        "Crear un grupo",   // es_es
        "Criar um grupo",   // pt_br
        "Создать группу",   // ru_ru
        "Grup oluştur",     // tr_tr
        "Utwórz grupę",     // pl_pl
        "Create a group",   // en_us
    ];

    pub fn create_a_group_and_get_an_invite_code() -> &'static str {
        pick(&TABLE_CREATE_A_GROUP_AND_GET_AN_INVITE_CODE, active())
    }

    pub fn create_a_group_and_get_an_invite_code_in(lang: Lang) -> &'static str {
        pick(&TABLE_CREATE_A_GROUP_AND_GET_AN_INVITE_CODE, lang)
    }

    static TABLE_CREATE_A_GROUP_AND_GET_AN_INVITE_CODE: [&str; Lang::COUNT] = [
        "创建小组并生成邀请码",                            // zh_cn
        "建立小組並產生邀請碼",                            // zh_tw
        "グループを作成して招待コードを生成",              // ja_jp
        "그룹을 만들고 초대 코드 생성",                    // ko_kr
        "Gruppe erstellen und Einladungscode erhalten",    // de_de
        "Créez un groupe et obtenez un code d'invitation", // fr_fr
        "Crea un grupo y obtén un código de invitación",   // es_es
        "Crie um grupo e receba um código de convite",     // pt_br
        "Создайте группу и получите код приглашения",      // ru_ru
        "Grup oluştur ve davet kodu al",                   // tr_tr
        "Utwórz grupę i otrzymaj kod zaproszenia",         // pl_pl
        "Create a group and get an invite code",           // en_us
    ];

    pub fn done() -> &'static str {
        pick(&TABLE_DONE, active())
    }

    pub fn done_in(lang: Lang) -> &'static str {
        pick(&TABLE_DONE, lang)
    }

    static TABLE_DONE: [&str; Lang::COUNT] = [
        "完成！",      // zh_cn
        "完成！",      // zh_tw
        "完了！",      // ja_jp
        "완료!",       // ko_kr
        "Fertig!",     // de_de
        "Terminé !",   // fr_fr
        "¡Listo!",     // es_es
        "Concluído!",  // pt_br
        "Готово!",     // ru_ru
        "Tamamlandı!", // tr_tr
        "Gotowe!",     // pl_pl
        "Done!",       // en_us
    ];

    pub fn download_the_conic_nexus_extension() -> &'static str {
        pick(&TABLE_DOWNLOAD_THE_CONIC_NEXUS_EXTENSION, active())
    }

    pub fn download_the_conic_nexus_extension_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOAD_THE_CONIC_NEXUS_EXTENSION, lang)
    }

    static TABLE_DOWNLOAD_THE_CONIC_NEXUS_EXTENSION: [&str; Lang::COUNT] = [
        "下载 Conic Nexus 扩展",                 // zh_cn
        "下載 Conic Nexus 擴充功能",             // zh_tw
        "Conic Nexus 拡張をダウンロード",        // ja_jp
        "Conic Nexus 확장 다운로드",             // ko_kr
        "Conic-Nexus-Erweiterung herunterladen", // de_de
        "Télécharger l'extension Conic Nexus",   // fr_fr
        "Descargar la extensión de Conic Nexus", // es_es
        "Baixar a extensão do Conic Nexus",      // pt_br
        "Скачать расширение Conic Nexus",        // ru_ru
        "Conic Nexus uzantısını indir",          // tr_tr
        "Pobierz rozszerzenie Conic Nexus",      // pl_pl
        "Download the Conic Nexus extension",    // en_us
    ];

    pub fn downloading_the_conic_nexus_extension() -> &'static str {
        pick(&TABLE_DOWNLOADING_THE_CONIC_NEXUS_EXTENSION, active())
    }

    pub fn downloading_the_conic_nexus_extension_in(lang: Lang) -> &'static str {
        pick(&TABLE_DOWNLOADING_THE_CONIC_NEXUS_EXTENSION, lang)
    }

    static TABLE_DOWNLOADING_THE_CONIC_NEXUS_EXTENSION: [&str; Lang::COUNT] = [
        "正在下载 Conic Nexus 扩展",                    // zh_cn
        "正在下載 Conic Nexus 擴充功能",                // zh_tw
        "Conic Nexus 拡張をダウンロードしています",     // ja_jp
        "Conic Nexus 확장을 다운로드하는 중",           // ko_kr
        "Conic-Nexus-Erweiterung wird heruntergeladen", // de_de
        "Téléchargement de l'extension Conic Nexus",    // fr_fr
        "Descargando la extensión de Conic Nexus",      // es_es
        "Baixando a extensão do Conic Nexus",           // pt_br
        "Загрузка расширения Conic Nexus",              // ru_ru
        "Conic Nexus uzantısı indiriliyor",             // tr_tr
        "Pobieranie rozszerzenia Conic Nexus",          // pl_pl
        "Downloading the Conic Nexus extension",        // en_us
    ];

    pub fn enter_the_invite_code_your_friend_sent_you_to_connect() -> &'static str {
        pick(
            &TABLE_ENTER_THE_INVITE_CODE_YOUR_FRIEND_SENT_YOU_TO_CONNECT,
            active(),
        )
    }

    pub fn enter_the_invite_code_your_friend_sent_you_to_connect_in(lang: Lang) -> &'static str {
        pick(
            &TABLE_ENTER_THE_INVITE_CODE_YOUR_FRIEND_SENT_YOU_TO_CONNECT,
            lang,
        )
    }

    static TABLE_ENTER_THE_INVITE_CODE_YOUR_FRIEND_SENT_YOU_TO_CONNECT: [&str; Lang::COUNT] = [
        "输入好友发给你的邀请码以连接", // zh_cn
        "輸入好友傳給你的邀請碼以連線", // zh_tw
        "接続するには、フレンドから送られた招待コードを入力してください", // ja_jp
        "연결하려면 친구가 보낸 초대 코드를 입력하세요", // ko_kr
        "Gib den Einladungscode ein, den dein Freund dir geschickt hat, um dich zu verbinden", // de_de
        "Saisissez le code d'invitation envoyé par votre ami pour vous connecter", // fr_fr
        "Introduce el código de invitación que te envió tu amigo para conectarte", // es_es
        "Digite o código de convite que seu amigo enviou para se conectar",        // pt_br
        "Введите код приглашения, отправленный другом, чтобы подключиться",        // ru_ru
        "Bağlanmak için arkadaşınızın gönderdiği davet kodunu girin",              // tr_tr
        "Wpisz kod zaproszenia przesłany przez znajomego, aby się połączyć",       // pl_pl
        "Enter the invite code your friend sent you to connect",                   // en_us
    ];

    pub fn host() -> &'static str {
        pick(&TABLE_HOST, active())
    }

    pub fn host_in(lang: Lang) -> &'static str {
        pick(&TABLE_HOST, lang)
    }

    static TABLE_HOST: [&str; Lang::COUNT] = [
        "主机",      // zh_cn
        "主機",      // zh_tw
        "ホスト",    // ja_jp
        "호스트",    // ko_kr
        "Host",      // de_de
        "Hôte",      // fr_fr
        "Anfitrión", // es_es
        "Anfitrião", // pt_br
        "Хост",      // ru_ru
        "Sunucu",    // tr_tr
        "Host",      // pl_pl
        "Host",      // en_us
    ];

    pub fn how_well_multiplayer_works_depends_on_your_network_environment_and_the_other_participants_if_it_fails_try_improving_your_nat_type_or_connect_to_a_network_with_ipv6_to_make_it_more_likely_to_succeed()
    -> &'static str {
        pick(&TABLE_HOW_WELL_MULTIPLAYER_WORKS_DEPENDS_ON_YOUR_NETWORK_ENVIRONMENT_AND_THE_OTHER_PARTICIPANTS_IF_IT_FAILS_TRY_IMPROVING_YOUR_NAT_TYPE_OR_CONNECT_TO_A_NETWORK_WITH_IPV6_TO_MAKE_IT_MORE_LIKELY_TO_SUCCEED, active())
    }

    pub fn how_well_multiplayer_works_depends_on_your_network_environment_and_the_other_participants_if_it_fails_try_improving_your_nat_type_or_connect_to_a_network_with_ipv6_to_make_it_more_likely_to_succeed_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_HOW_WELL_MULTIPLAYER_WORKS_DEPENDS_ON_YOUR_NETWORK_ENVIRONMENT_AND_THE_OTHER_PARTICIPANTS_IF_IT_FAILS_TRY_IMPROVING_YOUR_NAT_TYPE_OR_CONNECT_TO_A_NETWORK_WITH_IPV6_TO_MAKE_IT_MORE_LIKELY_TO_SUCCEED, lang)
    }

    static TABLE_HOW_WELL_MULTIPLAYER_WORKS_DEPENDS_ON_YOUR_NETWORK_ENVIRONMENT_AND_THE_OTHER_PARTICIPANTS_IF_IT_FAILS_TRY_IMPROVING_YOUR_NAT_TYPE_OR_CONNECT_TO_A_NETWORK_WITH_IPV6_TO_MAKE_IT_MORE_LIKELY_TO_SUCCEED: [&str; Lang::COUNT] = [
        "联机体验取决于你和其他参与者的网络环境。如果联机失败，请尝试改善 NAT 类型，或连接到有 IPV6 的网络以提升联机成功率", // zh_cn
        "連線體驗取決於你和其他參與者的網路環境。如果連線失敗，請嘗試改善 NAT 類型，或連接到有 IPV6 的網路以提升連線成功率", // zh_tw
        "マルチプレイの品質は、あなたと他の参加者のネットワーク環境によって決まります。失敗した場合は NAT タイプの改善を試みるか、IPV6 のあるネットワークに接続すると成功率が上がります", // ja_jp
        "멀티플레이 품질은 나와 다른 참여자의 네트워크 환경에 따라 달라집니다. 실패하면 NAT 유형을 개선하거나 IPV6 네트워크에 연결해 성공률을 높여 보세요", // ko_kr
        "Wie gut das Mehrspieler-Erlebnis ist, hängt von deiner Netzwerkumgebung und der der anderen Teilnehmer ab. Wenn es fehlschlägt, versuche deinen NAT-Typ zu verbessern oder verbinde dich mit einem Netzwerk mit IPV6, um die Erfolgschancen zu erhöhen", // de_de
        "La qualité du multijoueur dépend de votre environnement réseau et de celui des autres participants. En cas d'échec, essayez d'améliorer votre type de NAT, ou connectez-vous à un réseau avec IPV6 pour augmenter vos chances", // fr_fr
        "La calidad del multijugador depende de tu entorno de red y del de los demás participantes. Si falla, intenta mejorar tu tipo de NAT o conéctate a una red con IPV6 para aumentar la probabilidad de éxito", // es_es
        "A qualidade do multijogador depende do seu ambiente de rede e do dos outros participantes. Se falhar, tente melhorar seu tipo de NAT ou conecte-se a uma rede com IPV6 para aumentar a chance de sucesso", // pt_br
        "Качество игры зависит от вашей сети и сети других участников. Если подключиться не удалось, попробуйте улучшить тип NAT или подключитесь к сети с IPV6, чтобы повысить шансы", // ru_ru
        "Çok oyunculu deneyim sizin ve diğer katılımcıların ağ ortamına bağlıdır. Başarısız olursa NAT türünüzü iyileştirmeyi deneyin veya başarı şansını artırmak için IPV6 destekli bir ağa bağlanın", // tr_tr
        "Jakość gry zależy od Twojego środowiska sieciowego i środowiska innych uczestników. Jeśli się nie powiedzie, spróbuj poprawić typ NAT lub połącz się z siecią z IPV6, aby zwiększyć szanse", // pl_pl
        "How well multiplayer works depends on your network environment and the other participants'. If it fails, try improving your NAT type, or connect to a network with IPv6 to make it more likely to succeed.", // en_us
    ];

    pub fn invite_code_click_to_copy() -> &'static str {
        pick(&TABLE_INVITE_CODE_CLICK_TO_COPY, active())
    }

    pub fn invite_code_click_to_copy_in(lang: Lang) -> &'static str {
        pick(&TABLE_INVITE_CODE_CLICK_TO_COPY, lang)
    }

    static TABLE_INVITE_CODE_CLICK_TO_COPY: [&str; Lang::COUNT] = [
        "邀请码（点击复制）",                           // zh_cn
        "邀請碼（點擊複製）",                           // zh_tw
        "招待コード（クリックでコピー）",               // ja_jp
        "초대 코드 (클릭하여 복사)",                    // ko_kr
        "Einladungscode (zum Kopieren klicken)",        // de_de
        "Code d'invitation (cliquer pour copier)",      // fr_fr
        "Código de invitación (clic para copiar)",      // es_es
        "Código de convite (clique para copiar)",       // pt_br
        "Код приглашения (нажмите, чтобы скопировать)", // ru_ru
        "Davet kodu (kopyalamak için tıklayın)",        // tr_tr
        "Kod zaproszenia (kliknij, aby skopiować)",     // pl_pl
        "Invite code (click to copy)",                  // en_us
    ];

    pub fn invite_code_format_u_bbbb_aaaa_kkkk_aaaa() -> &'static str {
        pick(&TABLE_INVITE_CODE_FORMAT_U_BBBB_AAAA_KKKK_AAAA, active())
    }

    pub fn invite_code_format_u_bbbb_aaaa_kkkk_aaaa_in(lang: Lang) -> &'static str {
        pick(&TABLE_INVITE_CODE_FORMAT_U_BBBB_AAAA_KKKK_AAAA, lang)
    }

    static TABLE_INVITE_CODE_FORMAT_U_BBBB_AAAA_KKKK_AAAA: [&str; Lang::COUNT] = [
        "邀请码格式：U/BBBB-AAAA-KKKK-AAAA",                   // zh_cn
        "邀請碼格式：U/BBBB-AAAA-KKKK-AAAA",                   // zh_tw
        "招待コードの形式：U/BBBB-AAAA-KKKK-AAAA",             // ja_jp
        "초대 코드 형식: U/BBBB-AAAA-KKKK-AAAA",               // ko_kr
        "Format des Einladungscodes: U/BBBB-AAAA-KKKK-AAAA",   // de_de
        "Format du code d'invitation : U/BBBB-AAAA-KKKK-AAAA", // fr_fr
        "Formato del código de invitación: U/BBBB-AAAA-KKKK-AAAA", // es_es
        "Formato do código de convite: U/BBBB-AAAA-KKKK-AAAA", // pt_br
        "Формат кода приглашения: U/BBBB-AAAA-KKKK-AAAA",      // ru_ru
        "Davet kodu biçimi: U/BBBB-AAAA-KKKK-AAAA",            // tr_tr
        "Format kodu zaproszenia: U/BBBB-AAAA-KKKK-AAAA",      // pl_pl
        "Invite code format: U/BBBB-AAAA-KKKK-AAAA",           // en_us
    ];

    pub fn join() -> &'static str {
        pick(&TABLE_JOIN, active())
    }

    pub fn join_in(lang: Lang) -> &'static str {
        pick(&TABLE_JOIN, lang)
    }

    static TABLE_JOIN: [&str; Lang::COUNT] = [
        "加入",           // zh_cn
        "加入",           // zh_tw
        "参加",           // ja_jp
        "참가",           // ko_kr
        "Beitreten",      // de_de
        "Rejoindre",      // fr_fr
        "Unirse",         // es_es
        "Entrar",         // pt_br
        "Присоединиться", // ru_ru
        "Katıl",          // tr_tr
        "Dołącz",         // pl_pl
        "Join",           // en_us
    ];

    pub fn join_a_group() -> &'static str {
        pick(&TABLE_JOIN_A_GROUP, active())
    }

    pub fn join_a_group_in(lang: Lang) -> &'static str {
        pick(&TABLE_JOIN_A_GROUP, lang)
    }

    static TABLE_JOIN_A_GROUP: [&str; Lang::COUNT] = [
        "加入小组",                // zh_cn
        "加入小組",                // zh_tw
        "グループに参加",          // ja_jp
        "그룹 참가",               // ko_kr
        "Gruppe beitreten",        // de_de
        "Rejoindre un groupe",     // fr_fr
        "Unirse a un grupo",       // es_es
        "Entrar em um grupo",      // pt_br
        "Присоединиться к группе", // ru_ru
        "Gruba katıl",             // tr_tr
        "Dołącz do grupy",         // pl_pl
        "Join a group",            // en_us
    ];

    pub fn join_with_an_invite_code_and_enter_the_world() -> &'static str {
        pick(
            &TABLE_JOIN_WITH_AN_INVITE_CODE_AND_ENTER_THE_WORLD,
            active(),
        )
    }

    pub fn join_with_an_invite_code_and_enter_the_world_in(lang: Lang) -> &'static str {
        pick(&TABLE_JOIN_WITH_AN_INVITE_CODE_AND_ENTER_THE_WORLD, lang)
    }

    static TABLE_JOIN_WITH_AN_INVITE_CODE_AND_ENTER_THE_WORLD: [&str; Lang::COUNT] = [
        "通过邀请码加入小组后进入世界",                                // zh_cn
        "透過邀請碼加入小組後進入世界",                                // zh_tw
        "招待コードでグループに参加してワールドへ",                    // ja_jp
        "초대 코드로 그룹에 참가해 월드로 이동",                       // ko_kr
        "Mit einem Einladungscode beitreten und die Welt betreten",    // de_de
        "Rejoindre avec un code d'invitation et entrer dans le monde", // fr_fr
        "Únete con un código de invitación y entra al mundo",          // es_es
        "Entre com um código de convite e acesse o mundo",             // pt_br
        "Присоединитесь по коду приглашения и войдите в мир",          // ru_ru
        "Davet koduyla katıl ve dünyaya gir",                          // tr_tr
        "Dołącz z kodem zaproszenia i wejdź do świata",                // pl_pl
        "Join with an invite code and enter the world",                // en_us
    ];

    pub fn leave_group() -> &'static str {
        pick(&TABLE_LEAVE_GROUP, active())
    }

    pub fn leave_group_in(lang: Lang) -> &'static str {
        pick(&TABLE_LEAVE_GROUP, lang)
    }

    static TABLE_LEAVE_GROUP: [&str; Lang::COUNT] = [
        "退出小组",          // zh_cn
        "退出小組",          // zh_tw
        "グループを退出",    // ja_jp
        "그룹 나가기",       // ko_kr
        "Gruppe verlassen",  // de_de
        "Quitter le groupe", // fr_fr
        "Salir del grupo",   // es_es
        "Sair do grupo",     // pt_br
        "Покинуть группу",   // ru_ru
        "Gruptan ayrıl",     // tr_tr
        "Opuść grupę",       // pl_pl
        "Leave group",       // en_us
    ];

    pub fn please_note_that_you_must_strictly_obey_all_laws_and_regulations_of_your_country_and_region_throughout_the_whole_multiplayer_session()
    -> &'static str {
        pick(&TABLE_PLEASE_NOTE_THAT_YOU_MUST_STRICTLY_OBEY_ALL_LAWS_AND_REGULATIONS_OF_YOUR_COUNTRY_AND_REGION_THROUGHOUT_THE_WHOLE_MULTIPLAYER_SESSION, active())
    }

    pub fn please_note_that_you_must_strictly_obey_all_laws_and_regulations_of_your_country_and_region_throughout_the_whole_multiplayer_session_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_PLEASE_NOTE_THAT_YOU_MUST_STRICTLY_OBEY_ALL_LAWS_AND_REGULATIONS_OF_YOUR_COUNTRY_AND_REGION_THROUGHOUT_THE_WHOLE_MULTIPLAYER_SESSION, lang)
    }

    static TABLE_PLEASE_NOTE_THAT_YOU_MUST_STRICTLY_OBEY_ALL_LAWS_AND_REGULATIONS_OF_YOUR_COUNTRY_AND_REGION_THROUGHOUT_THE_WHOLE_MULTIPLAYER_SESSION: [&str; Lang::COUNT] = [
        "请注意，在多人联机全过程中，你必须严格遵守所在国家与地区的全部法律法规。", // zh_cn
        "請注意，在多人連線的整個過程中，你必須嚴格遵守所在國家與地區的全部法律法規。", // zh_tw
        "注意：マルチプレイの間、あなたは所在する国と地域のすべての法令を厳守しなければなりません。", // ja_jp
        "주의: 멀티플레이 전 과정에서 귀하는 거주 국가와 지역의 모든 법률과 규정을 엄격히 준수해야 합니다.", // ko_kr
        "Beachte, dass du während der gesamten Mehrspieler-Sitzung alle Gesetze und Vorschriften deines Landes und deiner Region strikt einhalten musst.", // de_de
        "Veuillez noter que vous devez strictement respecter toutes les lois et réglementations de votre pays et de votre région pendant toute la session multijoueur.", // fr_fr
        "Ten en cuenta que debes cumplir estrictamente todas las leyes y normativas de tu país y región durante toda la sesión multijugador.", // es_es
        "Observe que você deve cumprir rigorosamente todas as leis e regulamentos do seu país e região durante toda a sessão multijogador.", // pt_br
        "Обратите внимание: на протяжении всей сетевой игры вы обязаны строго соблюдать все законы и правила вашей страны и региона.", // ru_ru
        "Çok oyunculu oturum boyunca bulunduğunuz ülke ve bölgenin tüm yasa ve düzenlemelerine kesinlikle uymanız gerektiğini unutmayın.", // tr_tr
        "Pamiętaj, że przez cały czas trwania sesji wieloosobowej musisz ściśle przestrzegać wszystkich przepisów prawa swojego kraju i regionu.", // pl_pl
        "Please note that you must strictly obey all laws and regulations of your country and region throughout the whole multiplayer session.", // en_us
    ];

    pub fn preparing_to_download_the_conic_nexus_extension() -> &'static str {
        pick(
            &TABLE_PREPARING_TO_DOWNLOAD_THE_CONIC_NEXUS_EXTENSION,
            active(),
        )
    }

    pub fn preparing_to_download_the_conic_nexus_extension_in(lang: Lang) -> &'static str {
        pick(&TABLE_PREPARING_TO_DOWNLOAD_THE_CONIC_NEXUS_EXTENSION, lang)
    }

    static TABLE_PREPARING_TO_DOWNLOAD_THE_CONIC_NEXUS_EXTENSION: [&str; Lang::COUNT] = [
        "准备下载 Conic Nexus 扩展",                                // zh_cn
        "準備下載 Conic Nexus 擴充功能",                            // zh_tw
        "Conic Nexus 拡張のダウンロードを準備しています",           // ja_jp
        "Conic Nexus 확장 다운로드 준비 중",                        // ko_kr
        "Download der Conic-Nexus-Erweiterung wird vorbereitet",    // de_de
        "Préparation du téléchargement de l'extension Conic Nexus", // fr_fr
        "Preparando la descarga de la extensión de Conic Nexus",    // es_es
        "Preparando o download da extensão do Conic Nexus",         // pt_br
        "Подготовка к загрузке расширения Conic Nexus",             // ru_ru
        "Conic Nexus uzantısı indirmesi hazırlanıyor",              // tr_tr
        "Przygotowywanie pobierania rozszerzenia Conic Nexus",      // pl_pl
        "Preparing to download the Conic Nexus extension",          // en_us
    ];

    pub fn scanning_for_lan_worlds() -> &'static str {
        pick(&TABLE_SCANNING_FOR_LAN_WORLDS, active())
    }

    pub fn scanning_for_lan_worlds_in(lang: Lang) -> &'static str {
        pick(&TABLE_SCANNING_FOR_LAN_WORLDS, lang)
    }

    static TABLE_SCANNING_FOR_LAN_WORLDS: [&str; Lang::COUNT] = [
        "扫描局域网世界...",                   // zh_cn
        "掃描區域網路世界...",                 // zh_tw
        "LAN ワールドを検索しています...",     // ja_jp
        "LAN 월드 검색 중...",                 // ko_kr
        "LAN-Welten werden gesucht...",        // de_de
        "Recherche de mondes LAN...",          // fr_fr
        "Buscando mundos en LAN...",           // es_es
        "Procurando mundos na LAN...",         // pt_br
        "Поиск миров в локальной сети...",     // ru_ru
        "LAN dünyaları taranıyor...",          // tr_tr
        "Wyszukiwanie światów w sieci LAN...", // pl_pl
        "Scanning for LAN worlds...",          // en_us
    ];

    pub fn send_the_invite_code_below_to_your_friends_and_remind_them_to_enter_it_in_the_launcher_to_join_the_group()
    -> &'static str {
        pick(&TABLE_SEND_THE_INVITE_CODE_BELOW_TO_YOUR_FRIENDS_AND_REMIND_THEM_TO_ENTER_IT_IN_THE_LAUNCHER_TO_JOIN_THE_GROUP, active())
    }

    pub fn send_the_invite_code_below_to_your_friends_and_remind_them_to_enter_it_in_the_launcher_to_join_the_group_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_SEND_THE_INVITE_CODE_BELOW_TO_YOUR_FRIENDS_AND_REMIND_THEM_TO_ENTER_IT_IN_THE_LAUNCHER_TO_JOIN_THE_GROUP, lang)
    }

    static TABLE_SEND_THE_INVITE_CODE_BELOW_TO_YOUR_FRIENDS_AND_REMIND_THEM_TO_ENTER_IT_IN_THE_LAUNCHER_TO_JOIN_THE_GROUP: [&str; Lang::COUNT] = [
        "请把下面的邀请码发送给好友，并提醒他们在启动器中输入邀请码加入小组", // zh_cn
        "請把下面的邀請碼傳送給好友，並提醒他們在啟動器中輸入邀請碼加入小組", // zh_tw
        "下の招待コードをフレンドに送り、ランチャーで招待コードを入力してグループに参加するよう伝えてください", // ja_jp
        "아래 초대 코드를 친구에게 보내고 런처에서 초대 코드를 입력해 그룹에 참가하라고 알려 주세요", // ko_kr
        "Sende den Einladungscode unten an deine Freunde und erinnere sie daran, ihn im Launcher einzugeben, um der Gruppe beizutreten.", // de_de
        "Envoyez le code d'invitation ci-dessous à vos amis et rappelez-leur de le saisir dans le lanceur pour rejoindre le groupe.", // fr_fr
        "Envía el código de invitación de abajo a tus amigos y recuérdales que lo introduzcan en el lanzador para unirse al grupo.", // es_es
        "Envie o código de convite abaixo aos seus amigos e lembre-os de digitá-lo no launcher para entrar no grupo.", // pt_br
        "Отправьте код приглашения ниже друзьям и напомните им ввести его в лаунчере, чтобы присоединиться к группе.", // ru_ru
        "Aşağıdaki davet kodunu arkadaşlarınıza gönderin ve gruba katılmak için başlatıcıya kodu girmeleri gerektiğini hatırlatın.", // tr_tr
        "Wyślij poniższy kod zaproszenia znajomym i przypomnij im, aby wpisali go w launcherze, żeby dołączyć do grupy.", // pl_pl
        "Send the invite code below to your friends and remind them to enter it in the launcher to join the group.", // en_us
    ];

    pub fn something_went_wrong_with_the_connection_please_start_over() -> &'static str {
        pick(
            &TABLE_SOMETHING_WENT_WRONG_WITH_THE_CONNECTION_PLEASE_START_OVER,
            active(),
        )
    }

    pub fn something_went_wrong_with_the_connection_please_start_over_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_SOMETHING_WENT_WRONG_WITH_THE_CONNECTION_PLEASE_START_OVER,
            lang,
        )
    }

    static TABLE_SOMETHING_WENT_WRONG_WITH_THE_CONNECTION_PLEASE_START_OVER: [&str; Lang::COUNT] = [
        "连接出现问题，请重新开始",                     // zh_cn
        "連線出現問題，請重新開始",                     // zh_tw
        "接続に問題が発生しました。やり直してください", // ja_jp
        "연결에 문제가 발생했습니다. 다시 시작하세요",  // ko_kr
        "Bei der Verbindung ist ein Problem aufgetreten. Bitte starte neu.", // de_de
        "Un problème de connexion est survenu. Veuillez recommencer.", // fr_fr
        "Hubo un problema con la conexión. Vuelve a empezar.", // es_es
        "Algo deu errado com a conexão. Comece de novo.", // pt_br
        "Возникла проблема с подключением. Начните заново.", // ru_ru
        "Bağlantıda bir sorun oluştu. Lütfen baştan başlayın.", // tr_tr
        "Wystąpił problem z połączeniem. Zacznij od nowa.", // pl_pl
        "Something went wrong with the connection. Please start over.", // en_us
    ];

    pub fn start_download() -> &'static str {
        pick(&TABLE_START_DOWNLOAD, active())
    }

    pub fn start_download_in(lang: Lang) -> &'static str {
        pick(&TABLE_START_DOWNLOAD, lang)
    }

    static TABLE_START_DOWNLOAD: [&str; Lang::COUNT] = [
        "开始下载",                    // zh_cn
        "開始下載",                    // zh_tw
        "ダウンロードを開始",          // ja_jp
        "다운로드 시작",               // ko_kr
        "Download starten",            // de_de
        "Commencer le téléchargement", // fr_fr
        "Iniciar descarga",            // es_es
        "Iniciar download",            // pt_br
        "Начать загрузку",             // ru_ru
        "İndirmeyi başlat",            // tr_tr
        "Rozpocznij pobieranie",       // pl_pl
        "Start download",              // en_us
    ];

    pub fn start_over() -> &'static str {
        pick(&TABLE_START_OVER, active())
    }

    pub fn start_over_in(lang: Lang) -> &'static str {
        pick(&TABLE_START_OVER, lang)
    }

    static TABLE_START_OVER: [&str; Lang::COUNT] = [
        "重新开始",         // zh_cn
        "重新開始",         // zh_tw
        "やり直す",         // ja_jp
        "다시 시작",        // ko_kr
        "Neu starten",      // de_de
        "Recommencer",      // fr_fr
        "Volver a empezar", // es_es
        "Começar de novo",  // pt_br
        "Начать заново",    // ru_ru
        "Baştan başla",     // tr_tr
        "Zacznij od nowa",  // pl_pl
        "Start over",       // en_us
    ];

    pub fn start_the_game_open_a_single_player_save_and_press_esc_then_choose_open_to_lan()
    -> &'static str {
        pick(
            &TABLE_START_THE_GAME_OPEN_A_SINGLE_PLAYER_SAVE_AND_PRESS_ESC_THEN_CHOOSE_OPEN_TO_LAN,
            active(),
        )
    }

    pub fn start_the_game_open_a_single_player_save_and_press_esc_then_choose_open_to_lan_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_START_THE_GAME_OPEN_A_SINGLE_PLAYER_SAVE_AND_PRESS_ESC_THEN_CHOOSE_OPEN_TO_LAN,
            lang,
        )
    }

    static TABLE_START_THE_GAME_OPEN_A_SINGLE_PLAYER_SAVE_AND_PRESS_ESC_THEN_CHOOSE_OPEN_TO_LAN:
        [&str; Lang::COUNT] = [
        "请启动游戏，打开单人存档，按下 ESC 键，选择「对局域网开放」", // zh_cn
        "請啟動遊戲，開啟單人存檔，按下 ESC 鍵，選擇「對區域網路開放」", // zh_tw
        "ゲームを起動し、シングルプレイのワールドを開いて ESC キーを押し、「LAN に公開」を選択してください", // ja_jp
        "게임을 실행하고 싱글 플레이 저장을 연 뒤 ESC 키를 누르고 「LAN에 개방」을 선택하세요", // ko_kr
        "Starte das Spiel, öffne einen Einzelspieler-Spielstand und drücke ESC, dann wähle „Für LAN öffnen“", // de_de
        "Lancez le jeu, ouvrez une sauvegarde solo et appuyez sur ÉCHAP, puis choisissez « Ouvrir sur le LAN »", // fr_fr
        "Inicia el juego, abre una partida de un jugador y pulsa ESC, luego elige «Abrir en LAN»", // es_es
        "Inicie o jogo, abra um save de um jogador e pressione ESC, depois escolha «Abrir para LAN»", // pt_br
        "Запустите игру, откройте сохранение для одного игрока, нажмите ESC и выберите «Открыть для локальной сети»", // ru_ru
        "Oyunu başlatın, tek oyunculu bir kaydı açın, ESC tuşuna basın ve «LAN'a aç» seçeneğini seçin", // tr_tr
        "Uruchom grę, otwórz zapis dla jednego gracza, naciśnij ESC i wybierz „Otwórz w sieci LAN”", // pl_pl
        "Start the game, open a single-player save and press ESC, then choose \"Open to LAN\".", // en_us
    ];

    pub fn stop_download() -> &'static str {
        pick(&TABLE_STOP_DOWNLOAD, active())
    }

    pub fn stop_download_in(lang: Lang) -> &'static str {
        pick(&TABLE_STOP_DOWNLOAD, lang)
    }

    static TABLE_STOP_DOWNLOAD: [&str; Lang::COUNT] = [
        "停止下载",                  // zh_cn
        "停止下載",                  // zh_tw
        "ダウンロードを停止",        // ja_jp
        "다운로드 중지",             // ko_kr
        "Download stoppen",          // de_de
        "Arrêter le téléchargement", // fr_fr
        "Detener descarga",          // es_es
        "Parar download",            // pt_br
        "Остановить загрузку",       // ru_ru
        "İndirmeyi durdur",          // tr_tr
        "Zatrzymaj pobieranie",      // pl_pl
        "Stop download",             // en_us
    ];

    pub fn the_conic_nexus_extension_is_built_on_easytier_and_implements_the_scaffolding_protocol_so_it_can_play_together_with_many_other_launchers_hmcl_included()
    -> &'static str {
        pick(&TABLE_THE_CONIC_NEXUS_EXTENSION_IS_BUILT_ON_EASYTIER_AND_IMPLEMENTS_THE_SCAFFOLDING_PROTOCOL_SO_IT_CAN_PLAY_TOGETHER_WITH_MANY_OTHER_LAUNCHERS_HMCL_INCLUDED, active())
    }

    pub fn the_conic_nexus_extension_is_built_on_easytier_and_implements_the_scaffolding_protocol_so_it_can_play_together_with_many_other_launchers_hmcl_included_in(
        lang: Lang,
    ) -> &'static str {
        pick(&TABLE_THE_CONIC_NEXUS_EXTENSION_IS_BUILT_ON_EASYTIER_AND_IMPLEMENTS_THE_SCAFFOLDING_PROTOCOL_SO_IT_CAN_PLAY_TOGETHER_WITH_MANY_OTHER_LAUNCHERS_HMCL_INCLUDED, lang)
    }

    static TABLE_THE_CONIC_NEXUS_EXTENSION_IS_BUILT_ON_EASYTIER_AND_IMPLEMENTS_THE_SCAFFOLDING_PROTOCOL_SO_IT_CAN_PLAY_TOGETHER_WITH_MANY_OTHER_LAUNCHERS_HMCL_INCLUDED: [&str; Lang::COUNT] = [
        "Conic Nexus 扩展基于 Easytier 构建，且实现了 Scaffolding 协议，可以与其他包括 HMCL 在内的很多启动器联机", // zh_cn
        "Conic Nexus 擴充功能基於 Easytier 建置，並實作了 Scaffolding 協定，可以與包括 HMCL 在內的許多啟動器一起連線", // zh_tw
        "Conic Nexus 拡張は Easytier を基盤に構築され、Scaffolding プロトコルを実装しているため、HMCL を含む多くのランチャーと一緒にマルチプレイできます", // ja_jp
        "Conic Nexus 확장은 Easytier를 기반으로 만들어졌고 Scaffolding 프로토콜을 구현하여 HMCL을 비롯한 여러 런처와 함께 멀티플레이할 수 있습니다", // ko_kr
        "Die Conic-Nexus-Erweiterung basiert auf Easytier und implementiert das Scaffolding-Protokoll, sodass sie mit vielen anderen Launchern, auch HMCL, zusammen spielen kann", // de_de
        "L'extension Conic Nexus est basée sur Easytier et implémente le protocole Scaffolding, ce qui permet de jouer avec de nombreux autres lanceurs, dont HMCL", // fr_fr
        "La extensión de Conic Nexus está basada en Easytier e implementa el protocolo Scaffolding, por lo que puede jugar con muchos otros lanzadores, incluido HMCL", // es_es
        "A extensão do Conic Nexus é baseada no Easytier e implementa o protocolo Scaffolding, então pode jogar junto com vários outros launchers, incluindo o HMCL", // pt_br
        "Расширение Conic Nexus построено на Easytier и реализует протокол Scaffolding, поэтому позволяет играть вместе со многими другими лаунчерами, включая HMCL", // ru_ru
        "Conic Nexus uzantısı Easytier üzerine kuruludur ve Scaffolding protokolünü uygular; bu sayede HMCL dahil birçok başlatıcıyla birlikte oynayabilir", // tr_tr
        "Rozszerzenie Conic Nexus opiera się na Easytier i implementuje protokół Scaffolding, dzięki czemu można grać razem z wieloma innymi launcher ami, w tym HMCL", // pl_pl
        "The Conic Nexus extension is built on EasyTier and implements the Scaffolding protocol, so it can play together with many other launchers, HMCL included.", // en_us
    ];

    pub fn the_room_code_appears_once_a_minecraft_world_has_been_found() -> &'static str {
        pick(
            &TABLE_THE_ROOM_CODE_APPEARS_ONCE_A_MINECRAFT_WORLD_HAS_BEEN_FOUND,
            active(),
        )
    }

    pub fn the_room_code_appears_once_a_minecraft_world_has_been_found_in(
        lang: Lang,
    ) -> &'static str {
        pick(
            &TABLE_THE_ROOM_CODE_APPEARS_ONCE_A_MINECRAFT_WORLD_HAS_BEEN_FOUND,
            lang,
        )
    }

    static TABLE_THE_ROOM_CODE_APPEARS_ONCE_A_MINECRAFT_WORLD_HAS_BEEN_FOUND: [&str; Lang::COUNT] = [
        "当扫描到 Minecraft 世界后，房间码将会显示", // zh_cn
        "當掃描到 Minecraft 世界後，房間碼將會顯示", // zh_tw
        "Minecraft のワールドが見つかると、ルームコードが表示されます", // ja_jp
        "Minecraft 월드가 검색되면 방 코드가 표시됩니다", // ko_kr
        "Der Raumcode erscheint, sobald eine Minecraft-Welt gefunden wurde.", // de_de
        "Le code de la salle s'affichera dès qu'un monde Minecraft sera détecté.", // fr_fr
        "El código de sala aparecerá cuando se detecte un mundo de Minecraft.", // es_es
        "O código da sala aparecerá quando um mundo do Minecraft for detectado.", // pt_br
        "Код комнаты появится, когда мир Minecraft будет найден.", // ru_ru
        "Bir Minecraft dünyası bulunduğunda oda kodu görünecek.", // tr_tr
        "Kod pokoju pojawi się, gdy świat Minecraft zostanie wykryty.", // pl_pl
        "The room code appears once a Minecraft world has been found.", // en_us
    ];

    pub fn trying_to_join_the_group() -> &'static str {
        pick(&TABLE_TRYING_TO_JOIN_THE_GROUP, active())
    }

    pub fn trying_to_join_the_group_in(lang: Lang) -> &'static str {
        pick(&TABLE_TRYING_TO_JOIN_THE_GROUP, lang)
    }

    static TABLE_TRYING_TO_JOIN_THE_GROUP: [&str; Lang::COUNT] = [
        "尝试加入小组...",                      // zh_cn
        "嘗試加入小組...",                      // zh_tw
        "グループに参加しています...",          // ja_jp
        "그룹에 참가하는 중...",                // ko_kr
        "Beitritt zur Gruppe wird versucht...", // de_de
        "Tentative de rejoindre le groupe...",  // fr_fr
        "Intentando unirse al grupo...",        // es_es
        "Tentando entrar no grupo...",          // pt_br
        "Попытка присоединиться к группе...",   // ru_ru
        "Gruba katılmayı deniyorum...",         // tr_tr
        "Próba dołączenia do grupy...",         // pl_pl
        "Trying to join the group...",          // en_us
    ];

    pub fn waiting_for_other_players_to_join() -> &'static str {
        pick(&TABLE_WAITING_FOR_OTHER_PLAYERS_TO_JOIN, active())
    }

    pub fn waiting_for_other_players_to_join_in(lang: Lang) -> &'static str {
        pick(&TABLE_WAITING_FOR_OTHER_PLAYERS_TO_JOIN, lang)
    }

    static TABLE_WAITING_FOR_OTHER_PLAYERS_TO_JOIN: [&str; Lang::COUNT] = [
        "等待其他玩家加入...",                        // zh_cn
        "等待其他玩家加入...",                        // zh_tw
        "他のプレイヤーの参加を待っています...",      // ja_jp
        "다른 플레이어의 참가를 기다리는 중...",      // ko_kr
        "Warte auf weitere Spieler...",               // de_de
        "En attente d'autres joueurs...",             // fr_fr
        "Esperando a que se unan otros jugadores...", // es_es
        "Aguardando outros jogadores entrarem...",    // pt_br
        "Ожидание других игроков...",                 // ru_ru
        "Diğer oyuncuların katılması bekleniyor...",  // tr_tr
        "Oczekiwanie na innych graczy...",            // pl_pl
        "Waiting for other players to join...",       // en_us
    ];

    pub fn your_network_environment() -> &'static str {
        pick(&TABLE_YOUR_NETWORK_ENVIRONMENT, active())
    }

    pub fn your_network_environment_in(lang: Lang) -> &'static str {
        pick(&TABLE_YOUR_NETWORK_ENVIRONMENT, lang)
    }

    static TABLE_YOUR_NETWORK_ENVIRONMENT: [&str; Lang::COUNT] = [
        "你的网络环境：{0}",                // zh_cn
        "你的網路環境：{0}",                // zh_tw
        "あなたのネットワーク環境：{0}",    // ja_jp
        "네트워크 환경: {0}",               // ko_kr
        "Deine Netzwerkumgebung: {0}",      // de_de
        "Votre environnement réseau : {0}", // fr_fr
        "Tu entorno de red: {0}",           // es_es
        "Seu ambiente de rede: {0}",        // pt_br
        "Ваше сетевое окружение: {0}",      // ru_ru
        "Ağ ortamınız: {0}",                // tr_tr
        "Twoje środowisko sieciowe: {0}",   // pl_pl
        "Your network environment: {}",     // en_us
    ];
}
