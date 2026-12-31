// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The per-instance settings drawer

/// InstanceSettings strings.
pub mod instance_settings {
    use super::super::{Lang, active, pick};

    pub fn added_at_the_beginning_of_the_launch_command() -> &'static str {
        pick(
            &TABLE_ADDED_AT_THE_BEGINNING_OF_THE_LAUNCH_COMMAND,
            active(),
        )
    }

    static TABLE_ADDED_AT_THE_BEGINNING_OF_THE_LAUNCH_COMMAND: [&str; Lang::COUNT] = [
        "将会添加至启动命令的开头",                         // zh_cn
        "將會新增至啟動命令的開頭",                         // zh_tw
        "起動コマンドの先頭に追加されます",                 // ja_jp
        "실행 명령 맨 앞에 추가됩니다",                     // ko_kr
        "Wird an den Anfang des Startbefehls eingefügt",    // de_de
        "Placée au début de la commande de lancement",      // fr_fr
        "Se añade al principio del comando de inicio",      // es_es
        "Adicionado ao início do comando de inicialização", // pt_br
        "Добавляется в начало команды запуска",             // ru_ru
        "Başlatma komutunun başına eklenir",                // tr_tr
        "Dodawane na początku polecenia uruchamiania",      // pl_pl
        "Added at the beginning of the launch command",     // en_us
    ];

    pub fn added_at_the_end_of_the_launch_script() -> &'static str {
        pick(&TABLE_ADDED_AT_THE_END_OF_THE_LAUNCH_SCRIPT, active())
    }

    static TABLE_ADDED_AT_THE_END_OF_THE_LAUNCH_SCRIPT: [&str; Lang::COUNT] = [
        "将会添加至启动脚本的最后一行",                   // zh_cn
        "將會新增至啟動腳本的最後一行",                   // zh_tw
        "起動スクリプトの末尾に追加されます",             // ja_jp
        "실행 스크립트 끝에 추가됩니다",                  // ko_kr
        "Wird ans Ende des Startskripts angehängt",       // de_de
        "Ajoutée à la fin du script de lancement",        // fr_fr
        "Se añade al final del script de inicio",         // es_es
        "Adicionado ao final do script de inicialização", // pt_br
        "Добавляется в конец сценария запуска",           // ru_ru
        "Başlatma betiğinin sonuna eklenir",              // tr_tr
        "Dodawane na końcu skryptu uruchamiania",         // pl_pl
        "Added at the end of the launch script",          // en_us
    ];

    pub fn added_before_the_launch_command() -> &'static str {
        pick(&TABLE_ADDED_BEFORE_THE_LAUNCH_COMMAND, active())
    }

    static TABLE_ADDED_BEFORE_THE_LAUNCH_COMMAND: [&str; Lang::COUNT] = [
        "将会添加至启动命令的前一行",                   // zh_cn
        "將會新增至啟動命令的前一行",                   // zh_tw
        "起動コマンドの前に追加されます",               // ja_jp
        "실행 명령 앞에 추가됩니다",                    // ko_kr
        "Wird vor dem Startbefehl eingefügt",           // de_de
        "Ajouté avant la commande de lancement",        // fr_fr
        "Se añade antes del comando de inicio",         // es_es
        "Adicionado antes do comando de inicialização", // pt_br
        "Добавляется перед командой запуска",           // ru_ru
        "Başlatma komutundan önce eklenir",             // tr_tr
        "Dodawane przed poleceniem uruchamiania",       // pl_pl
        "Added before the launch command",              // en_us
    ];

    pub fn additional_arguments_for_the_game() -> &'static str {
        pick(&TABLE_ADDITIONAL_ARGUMENTS_FOR_THE_GAME, active())
    }

    static TABLE_ADDITIONAL_ARGUMENTS_FOR_THE_GAME: [&str; Lang::COUNT] = [
        "添加游戏需要的其他参数",               // zh_cn
        "新增遊戲需要的其他參數",               // zh_tw
        "ゲームに渡す追加の引数です",           // ja_jp
        "게임에 전달되는 추가 인수입니다",      // ko_kr
        "Weitere Argumente für das Spiel",      // de_de
        "Arguments additionnels pour le jeu",   // fr_fr
        "Argumentos adicionales para el juego", // es_es
        "Argumentos adicionais para o jogo",    // pt_br
        "Дополнительные аргументы для игры",    // ru_ru
        "Oyun için ek argümanlar",              // tr_tr
        "Dodatkowe argumenty dla gry",          // pl_pl
        "Additional arguments for the game",    // en_us
    ];

    pub fn adds_dfml_ignoreinvalidminecraftcertificates_true_to_jvm_arguments() -> &'static str {
        pick(
            &TABLE_ADDS_DFML_IGNOREINVALIDMINECRAFTCERTIFICATES_TRUE_TO_JVM_ARGUMENTS,
            active(),
        )
    }

    static TABLE_ADDS_DFML_IGNOREINVALIDMINECRAFTCERTIFICATES_TRUE_TO_JVM_ARGUMENTS: [&str;
        Lang::COUNT] = [
        "将 -Dfml.ignoreInvalidMinecraftCertificates=true 添加到 JVM 参数中", // zh_cn
        "將 -Dfml.ignoreInvalidMinecraftCertificates=true 加入 JVM 參數中",   // zh_tw
        "JVM引数に -Dfml.ignoreInvalidMinecraftCertificates=true を追加します", // ja_jp
        "JVM 인수에 -Dfml.ignoreInvalidMinecraftCertificates=true를 추가합니다", // ko_kr
        "Fügt -Dfml.ignoreInvalidMinecraftCertificates=true zu den JVM-Argumenten hinzu", // de_de
        "Ajoute -Dfml.ignoreInvalidMinecraftCertificates=true aux arguments JVM", // fr_fr
        "Añade -Dfml.ignoreInvalidMinecraftCertificates=true a los argumentos JVM", // es_es
        "Adiciona -Dfml.ignoreInvalidMinecraftCertificates=true aos argumentos da JVM", // pt_br
        "Добавляет -Dfml.ignoreInvalidMinecraftCertificates=true в аргументы JVM", // ru_ru
        "JVM argümanlarına -Dfml.ignoreInvalidMinecraftCertificates=true ekler", // tr_tr
        "Dodaje -Dfml.ignoreInvalidMinecraftCertificates=true do argumentów JVM", // pl_pl
        "Adds -Dfml.ignoreInvalidMinecraftCertificates=true to JVM arguments", // en_us
    ];

    pub fn adds_dfml_ignorepatchdiscrepancies_true_to_jvm_arguments() -> &'static str {
        pick(
            &TABLE_ADDS_DFML_IGNOREPATCHDISCREPANCIES_TRUE_TO_JVM_ARGUMENTS,
            active(),
        )
    }

    static TABLE_ADDS_DFML_IGNOREPATCHDISCREPANCIES_TRUE_TO_JVM_ARGUMENTS: [&str; Lang::COUNT] = [
        "将 -Dfml.ignorePatchDiscrepancies=true 添加到 JVM 参数中", // zh_cn
        "將 -Dfml.ignorePatchDiscrepancies=true 加入 JVM 參數中",   // zh_tw
        "JVM引数に -Dfml.ignorePatchDiscrepancies=true を追加します", // ja_jp
        "JVM 인수에 -Dfml.ignorePatchDiscrepancies=true를 추가합니다", // ko_kr
        "Fügt -Dfml.ignorePatchDiscrepancies=true zu den JVM-Argumenten hinzu", // de_de
        "Ajoute -Dfml.ignorePatchDiscrepancies=true aux arguments JVM", // fr_fr
        "Añade -Dfml.ignorePatchDiscrepancies=true a los argumentos JVM", // es_es
        "Adiciona -Dfml.ignorePatchDiscrepancies=true aos argumentos da JVM", // pt_br
        "Добавляет -Dfml.ignorePatchDiscrepancies=true в аргументы JVM", // ru_ru
        "JVM argümanlarına -Dfml.ignorePatchDiscrepancies=true ekler", // tr_tr
        "Dodaje -Dfml.ignorePatchDiscrepancies=true do argumentów JVM", // pl_pl
        "Adds -Dfml.ignorePatchDiscrepancies=true to JVM arguments", // en_us
    ];

    pub fn advanced_launch_options() -> &'static str {
        pick(&TABLE_ADVANCED_LAUNCH_OPTIONS, active())
    }

    static TABLE_ADVANCED_LAUNCH_OPTIONS: [&str; Lang::COUNT] = [
        "高级启动选项",                      // zh_cn
        "進階啟動選項",                      // zh_tw
        "高度な起動オプション",              // ja_jp
        "고급 실행 옵션",                    // ko_kr
        "Erweiterte Startoptionen",          // de_de
        "Options de lancement avancées",     // fr_fr
        "Opciones de inicio avanzadas",      // es_es
        "Opções de inicialização avançadas", // pt_br
        "Дополнительные параметры запуска",  // ru_ru
        "Gelişmiş başlatma seçenekleri",     // tr_tr
        "Zaawansowane opcje uruchamiania",   // pl_pl
        "Advanced launch options",           // en_us
    ];

    pub fn appended_after_default_jvm_arguments() -> &'static str {
        pick(&TABLE_APPENDED_AFTER_DEFAULT_JVM_ARGUMENTS, active())
    }

    static TABLE_APPENDED_AFTER_DEFAULT_JVM_ARGUMENTS: [&str; Lang::COUNT] = [
        "将会放在默认 JVM 参数后面",                               // zh_cn
        "將會附加在預設 JVM 參數之後",                             // zh_tw
        "デフォルトのJVM引数の後に追加されます",                   // ja_jp
        "기본 JVM 인수 뒤에 추가됩니다",                           // ko_kr
        "Wird an die Standard-JVM-Argumente angehängt",            // de_de
        "Ajoutés après les arguments JVM par défaut",              // fr_fr
        "Se añaden después de los argumentos JVM predeterminados", // es_es
        "Adicionados após os argumentos padrão da JVM",            // pt_br
        "Добавляются после стандартных аргументов JVM",            // ru_ru
        "Varsayılan JVM argümanlarının sonuna eklenir",            // tr_tr
        "Dodawane po domyślnych argumentach JVM",                  // pl_pl
        "Appended after default JVM arguments",                    // en_us
    ];

    pub fn auto_allocate_memory() -> &'static str {
        pick(&TABLE_AUTO_ALLOCATE_MEMORY, active())
    }

    static TABLE_AUTO_ALLOCATE_MEMORY: [&str; Lang::COUNT] = [
        "自动分配内存",                         // zh_cn
        "自動分配記憶體",                       // zh_tw
        "メモリを自動割り当て",                 // ja_jp
        "메모리 자동 할당",                     // ko_kr
        "Speicher automatisch zuweisen",        // de_de
        "Allocation automatique de la mémoire", // fr_fr
        "Asignar memoria automáticamente",      // es_es
        "Alocar memória automaticamente",       // pt_br
        "Автоматическое выделение памяти",      // ru_ru
        "Belleği otomatik ayır",                // tr_tr
        "Automatyczne przydzielanie pamięci",   // pl_pl
        "Auto-allocate memory",                 // en_us
    ];

    pub fn background_dim() -> &'static str {
        pick(&TABLE_BACKGROUND_DIM, active())
    }

    static TABLE_BACKGROUND_DIM: [&str; Lang::COUNT] = [
        "背景暗化",                          // zh_cn
        "背景暗化",                          // zh_tw
        "背景を暗く",                        // ja_jp
        "배경 어둡게",                       // ko_kr
        "Hintergrund abdunkeln",             // de_de
        "Assombrissement de l'arrière-plan", // fr_fr
        "Oscurecimiento del fondo",          // es_es
        "Escurecimento do plano de fundo",   // pt_br
        "Затемнение фона",                   // ru_ru
        "Arka planı karartma",               // tr_tr
        "Przyciemnienie tła",                // pl_pl
        "Background dim",                    // en_us
    ];

    pub fn delete_instance() -> &'static str {
        pick(&TABLE_DELETE_INSTANCE, active())
    }

    static TABLE_DELETE_INSTANCE: [&str; Lang::COUNT] = [
        "删除实例",             // zh_cn
        "刪除實例",             // zh_tw
        "インスタンスを削除",   // ja_jp
        "인스턴스 삭제",        // ko_kr
        "Instanz löschen",      // de_de
        "Supprimer l'instance", // fr_fr
        "Eliminar instancia",   // es_es
        "Excluir instância",    // pt_br
        "Удалить сборку",       // ru_ru
        "Örneği sil",           // tr_tr
        "Usuń instancję",       // pl_pl
        "Delete instance",      // en_us
    ];

    pub fn deleting_this_instance_will_permanently_lose_all_saves_resource_packs_and_other_game_data()
    -> &'static str {
        pick(&TABLE_DELETING_THIS_INSTANCE_WILL_PERMANENTLY_LOSE_ALL_SAVES_RESOURCE_PACKS_AND_OTHER_GAME_DATA, active())
    }

    static TABLE_DELETING_THIS_INSTANCE_WILL_PERMANENTLY_LOSE_ALL_SAVES_RESOURCE_PACKS_AND_OTHER_GAME_DATA: [&str; Lang::COUNT] = [
        "一旦删除此实例，该实例下的存档、材质包等一切游戏数据都将丢失", // zh_cn
        "刪除此實例後，其中的存檔、資源包等所有遊戲資料都將永久遺失", // zh_tw
        "このインスタンスを削除すると、ワールド、リソースパック、その他のゲームデータがすべて失われます", // ja_jp
        "이 인스턴스를 삭제하면 모든 월드, 리소스 팩 및 기타 게임 데이터가 영구적으로 삭제됩니다", // ko_kr
        "Beim Löschen dieser Instanz gehen alle Welten, Ressourcenpakete und anderen Spieldaten endgültig verloren", // de_de
        "La suppression de cette instance entraînera la perte définitive de toutes les sauvegardes, packs de ressources et autres données de jeu", // fr_fr
        "Al eliminar esta instancia se perderán permanentemente todas las partidas guardadas, los paquetes de recursos y otros datos del juego", // es_es
        "Ao excluir esta instância, todos os mundos, pacotes de recursos e outros dados do jogo serão perdidos permanentemente", // pt_br
        "При удалении этой сборки будут безвозвратно утеряны все сохранения, ресурспаки и другие игровые данные", // ru_ru
        "Bu örneğin silinmesi tüm kayıtları, kaynak paketlerini ve diğer oyun verilerini kalıcı olarak kaybettirir", // tr_tr
        "Usunięcie tej instancji spowoduje bezpowrotną utratę wszystkich światów, paczek zasobów i innych danych gry", // pl_pl
        "Deleting this instance will permanently lose all saves, resource packs, and other game data", // en_us
    ];

    pub fn enable_instance_specific_settings() -> &'static str {
        pick(&TABLE_ENABLE_INSTANCE_SPECIFIC_SETTINGS, active())
    }

    static TABLE_ENABLE_INSTANCE_SPECIFIC_SETTINGS: [&str; Lang::COUNT] = [
        "启用实例独立设置",                                // zh_cn
        "啟用實例獨立設定",                                // zh_tw
        "インスタンス固有の設定を有効にする",              // ja_jp
        "인스턴스별 설정 활성화",                          // ko_kr
        "Instanzspezifische Einstellungen aktivieren",     // de_de
        "Activer les paramètres spécifiques à l'instance", // fr_fr
        "Activar ajustes específicos de la instancia",     // es_es
        "Ativar configurações específicas da instância",   // pt_br
        "Включить индивидуальные настройки сборки",        // ru_ru
        "Örneğe özel ayarları etkinleştir",                // tr_tr
        "Włącz indywidualne ustawienia instancji",         // pl_pl
        "Enable instance-specific settings",               // en_us
    ];

    pub fn execute_after_launch() -> &'static str {
        pick(&TABLE_EXECUTE_AFTER_LAUNCH, active())
    }

    static TABLE_EXECUTE_AFTER_LAUNCH: [&str; Lang::COUNT] = [
        "启动后执行",                    // zh_cn
        "啟動後執行",                    // zh_tw
        "起動後に実行",                  // ja_jp
        "실행 후 명령",                  // ko_kr
        "Nach dem Start ausführen",      // de_de
        "Exécuter après le lancement",   // fr_fr
        "Ejecutar después del inicio",   // es_es
        "Executar após a inicialização", // pt_br
        "Выполнять после запуска",       // ru_ru
        "Başlattıktan sonra çalıştır",   // tr_tr
        "Wykonaj po uruchomieniu",       // pl_pl
        "Execute after launch",          // en_us
    ];

    pub fn execute_before_launch() -> &'static str {
        pick(&TABLE_EXECUTE_BEFORE_LAUNCH, active())
    }

    static TABLE_EXECUTE_BEFORE_LAUNCH: [&str; Lang::COUNT] = [
        "启动前执行",                      // zh_cn
        "啟動前執行",                      // zh_tw
        "起動前に実行",                    // ja_jp
        "실행 전 명령",                    // ko_kr
        "Vor dem Start ausführen",         // de_de
        "Exécuter avant le lancement",     // fr_fr
        "Ejecutar antes del inicio",       // es_es
        "Executar antes da inicialização", // pt_br
        "Выполнять перед запуском",        // ru_ru
        "Başlatmadan önce çalıştır",       // tr_tr
        "Wykonaj przed uruchomieniem",     // pl_pl
        "Execute before launch",           // en_us
    ];

    pub fn extra_jvm_arguments() -> &'static str {
        pick(&TABLE_EXTRA_JVM_ARGUMENTS, active())
    }

    static TABLE_EXTRA_JVM_ARGUMENTS: [&str; Lang::COUNT] = [
        "添加 JVM 参数",                 // zh_cn
        "新增 JVM 參數",                 // zh_tw
        "追加のJVM引数",                 // ja_jp
        "추가 JVM 인수",                 // ko_kr
        "Zusätzliche JVM-Argumente",     // de_de
        "Arguments JVM supplémentaires", // fr_fr
        "Argumentos JVM adicionales",    // es_es
        "Argumentos extras da JVM",      // pt_br
        "Дополнительные аргументы JVM",  // ru_ru
        "Ek JVM argümanları",            // tr_tr
        "Dodatkowe argumenty JVM",       // pl_pl
        "Extra JVM arguments",           // en_us
    ];

    pub fn extra_class_paths() -> &'static str {
        pick(&TABLE_EXTRA_CLASS_PATHS, active())
    }

    static TABLE_EXTRA_CLASS_PATHS: [&str; Lang::COUNT] = [
        "添加类路径",                         // zh_cn
        "新增類別路徑",                       // zh_tw
        "追加のクラスパス",                   // ja_jp
        "추가 클래스 경로",                   // ko_kr
        "Zusätzliche Classpaths",             // de_de
        "Chemins de classes supplémentaires", // fr_fr
        "Rutas de clases adicionales",        // es_es
        "Caminhos de classe extras",          // pt_br
        "Дополнительные пути классов",        // ru_ru
        "Ek sınıf yolları",                   // tr_tr
        "Dodatkowe ścieżki klas",             // pl_pl
        "Extra class paths",                  // en_us
    ];

    pub fn extra_game_arguments() -> &'static str {
        pick(&TABLE_EXTRA_GAME_ARGUMENTS, active())
    }

    static TABLE_EXTRA_GAME_ARGUMENTS: [&str; Lang::COUNT] = [
        "添加游戏参数",                     // zh_cn
        "新增遊戲參數",                     // zh_tw
        "追加のゲーム引数",                 // ja_jp
        "추가 게임 인수",                   // ko_kr
        "Zusätzliche Spielargumente",       // de_de
        "Arguments de jeu supplémentaires", // fr_fr
        "Argumentos adicionales del juego", // es_es
        "Argumentos extras do jogo",        // pt_br
        "Дополнительные аргументы игры",    // ru_ru
        "Ek oyun argümanları",              // tr_tr
        "Dodatkowe argumenty gry",          // pl_pl
        "Extra game arguments",             // en_us
    ];

    pub fn fullscreen() -> &'static str {
        pick(&TABLE_FULLSCREEN, active())
    }

    static TABLE_FULLSCREEN: [&str; Lang::COUNT] = [
        "全屏",                // zh_cn
        "全螢幕",              // zh_tw
        "フルスクリーン",      // ja_jp
        "전체 화면",           // ko_kr
        "Vollbild",            // de_de
        "Plein écran",         // fr_fr
        "Pantalla completa",   // es_es
        "Tela cheia",          // pt_br
        "Полноэкранный режим", // ru_ru
        "Tam ekran",           // tr_tr
        "Pełny ekran",         // pl_pl
        "Fullscreen",          // en_us
    ];

    pub fn h() -> &'static str {
        pick(&TABLE_H, active())
    }

    static TABLE_H: [&str; Lang::COUNT] = [
        "高",   // zh_cn
        "高",   // zh_tw
        "高さ", // ja_jp
        "높이", // ko_kr
        "H",    // de_de
        "H",    // fr_fr
        "Alto", // es_es
        "A",    // pt_br
        "В",    // ru_ru
        "Y",    // tr_tr
        "W",    // pl_pl
        "H",    // en_us
    ];

    pub fn ignore_invalid_minecraft_certificates() -> &'static str {
        pick(&TABLE_IGNORE_INVALID_MINECRAFT_CERTIFICATES, active())
    }

    static TABLE_IGNORE_INVALID_MINECRAFT_CERTIFICATES: [&str; Lang::COUNT] = [
        "忽略无效的 Minecraft 凭证",                           // zh_cn
        "忽略無效的 Minecraft 憑證",                           // zh_tw
        "無効なMinecraft証明書を無視",                         // ja_jp
        "잘못된 Minecraft 인증서 무시",                        // ko_kr
        "Ungültige Minecraft-Zertifikate ignorieren",          // de_de
        "Ignorer les certificats Minecraft invalides",         // fr_fr
        "Ignorar certificados no válidos de Minecraft",        // es_es
        "Ignorar certificados inválidos do Minecraft",         // pt_br
        "Игнорировать недействительные сертификаты Minecraft", // ru_ru
        "Geçersiz Minecraft sertifikalarını yoksay",           // tr_tr
        "Ignoruj nieprawidłowe certyfikaty Minecraft",         // pl_pl
        "Ignore invalid Minecraft certificates",               // en_us
    ];

    pub fn ignore_patch_discrepancies() -> &'static str {
        pick(&TABLE_IGNORE_PATCH_DISCREPANCIES, active())
    }

    static TABLE_IGNORE_PATCH_DISCREPANCIES: [&str; Lang::COUNT] = [
        "忽略补丁差异",                      // zh_cn
        "忽略補丁差異",                      // zh_tw
        "パッチの不整合を無視",              // ja_jp
        "패치 불일치 무시",                  // ko_kr
        "Patch-Diskrepanzen ignorieren",     // de_de
        "Ignorer les divergences de patchs", // fr_fr
        "Ignorar discrepancias de parches",  // es_es
        "Ignorar divergências de patches",   // pt_br
        "Игнорировать расхождения патчей",   // ru_ru
        "Yama tutarsızlıklarını yoksay",     // tr_tr
        "Ignoruj rozbieżności łatek",        // pl_pl
        "Ignore patch discrepancies",        // en_us
    ];

    pub fn images() -> &'static str {
        pick(&TABLE_IMAGES, active())
    }

    static TABLE_IMAGES: [&str; Lang::COUNT] = [
        "图片",        // zh_cn
        "圖片",        // zh_tw
        "画像",        // ja_jp
        "이미지",      // ko_kr
        "Bilder",      // de_de
        "Images",      // fr_fr
        "Imágenes",    // es_es
        "Imagens",     // pt_br
        "Изображения", // ru_ru
        "Görüntüler",  // tr_tr
        "Obrazy",      // pl_pl
        "Images",      // en_us
    ];

    pub fn initial_game_window_size() -> &'static str {
        pick(&TABLE_INITIAL_GAME_WINDOW_SIZE, active())
    }

    static TABLE_INITIAL_GAME_WINDOW_SIZE: [&str; Lang::COUNT] = [
        "游戏窗口的初始大小",                     // zh_cn
        "遊戲視窗的初始大小",                     // zh_tw
        "ゲーム起動時のウィンドウサイズ",         // ja_jp
        "게임 창의 초기 크기",                    // ko_kr
        "Anfängliche Größe des Spielfensters",    // de_de
        "Taille initiale de la fenêtre du jeu",   // fr_fr
        "Tamaño inicial de la ventana del juego", // es_es
        "Tamanho inicial da janela do jogo",      // pt_br
        "Начальный размер игрового окна",         // ru_ru
        "Oyunun başlangıç pencere boyutu",        // tr_tr
        "Początkowy rozmiar okna gry",            // pl_pl
        "Initial game window size",               // en_us
    ];

    pub fn instance_settings() -> &'static str {
        pick(&TABLE_INSTANCE_SETTINGS, active())
    }

    static TABLE_INSTANCE_SETTINGS: [&str; Lang::COUNT] = [
        "实例设置",                   // zh_cn
        "實例設定",                   // zh_tw
        "インスタンス設定",           // ja_jp
        "인스턴스 설정",              // ko_kr
        "Instanzeinstellungen",       // de_de
        "Paramètres de l'instance",   // fr_fr
        "Ajustes de la instancia",    // es_es
        "Configurações da instância", // pt_br
        "Настройки сборки",           // ru_ru
        "Örnek ayarları",             // tr_tr
        "Ustawienia instancji",       // pl_pl
        "Instance settings",          // en_us
    ];

    pub fn java_garbage_collector() -> &'static str {
        pick(&TABLE_JAVA_GARBAGE_COLLECTOR, active())
    }

    static TABLE_JAVA_GARBAGE_COLLECTOR: [&str; Lang::COUNT] = [
        "Java 垃圾回收器",              // zh_cn
        "Java 垃圾回收器",              // zh_tw
        "Javaガベージコレクター",       // ja_jp
        "Java 가비지 컬렉터",           // ko_kr
        "Java-Garbage-Collector",       // de_de
        "Ramasse-miettes Java",         // fr_fr
        "Recolector de basura de Java", // es_es
        "Garbage collector do Java",    // pt_br
        "Сборщик мусора Java",          // ru_ru
        "Java çöp toplayıcı",           // tr_tr
        "Garbage collector Javy",       // pl_pl
        "Java garbage collector",       // en_us
    ];

    pub fn launch_options() -> &'static str {
        pick(&TABLE_LAUNCH_OPTIONS, active())
    }

    static TABLE_LAUNCH_OPTIONS: [&str; Lang::COUNT] = [
        "启动选项",                // zh_cn
        "啟動選項",                // zh_tw
        "起動オプション",          // ja_jp
        "실행 옵션",               // ko_kr
        "Startoptionen",           // de_de
        "Options de lancement",    // fr_fr
        "Opciones de inicio",      // es_es
        "Opções de inicialização", // pt_br
        "Параметры запуска",       // ru_ru
        "Başlatma seçenekleri",    // tr_tr
        "Opcje uruchamiania",      // pl_pl
        "Launch options",          // en_us
    ];

    pub fn maintenance() -> &'static str {
        pick(&TABLE_MAINTENANCE, active())
    }

    static TABLE_MAINTENANCE: [&str; Lang::COUNT] = [
        "维护",          // zh_cn
        "維護",          // zh_tw
        "メンテナンス",  // ja_jp
        "유지 관리",     // ko_kr
        "Wartung",       // de_de
        "Maintenance",   // fr_fr
        "Mantenimiento", // es_es
        "Manutenção",    // pt_br
        "Обслуживание",  // ru_ru
        "Bakım",         // tr_tr
        "Konserwacja",   // pl_pl
        "Maintenance",   // en_us
    ];

    pub fn manual_memory_allocation() -> &'static str {
        pick(&TABLE_MANUAL_MEMORY_ALLOCATION, active())
    }

    static TABLE_MANUAL_MEMORY_ALLOCATION: [&str; Lang::COUNT] = [
        "手动分配内存",                      // zh_cn
        "手動分配記憶體",                    // zh_tw
        "メモリを手動割り当て",              // ja_jp
        "메모리 수동 할당",                  // ko_kr
        "Manuelle Speicherzuweisung",        // de_de
        "Allocation manuelle de la mémoire", // fr_fr
        "Asignación manual de memoria",      // es_es
        "Alocação manual de memória",        // pt_br
        "Выделение памяти вручную",          // ru_ru
        "Elle bellek ayırma",                // tr_tr
        "Ręczne przydzielanie pamięci",      // pl_pl
        "Manual memory allocation",          // en_us
    ];

    pub fn manually_set_the_maximum_java_heap_size() -> &'static str {
        pick(&TABLE_MANUALLY_SET_THE_MAXIMUM_JAVA_HEAP_SIZE, active())
    }

    static TABLE_MANUALLY_SET_THE_MAXIMUM_JAVA_HEAP_SIZE: [&str; Lang::COUNT] = [
        "手动指定 Java 堆的最大大小",                           // zh_cn
        "手動指定 Java 堆積的最大大小",                         // zh_tw
        "Javaヒープの最大サイズを手動で設定します",             // ja_jp
        "Java 최대 힙 크기를 직접 설정합니다",                  // ko_kr
        "Legt die maximale Java-Heap-Größe manuell fest",       // de_de
        "Définit manuellement la taille maximale du tas Java",  // fr_fr
        "Define manualmente el tamaño máximo del heap de Java", // es_es
        "Define manualmente o tamanho máximo do heap do Java",  // pt_br
        "Задайте максимальный размер кучи Java вручную",        // ru_ru
        "Maksimum Java heap boyutunu elle ayarlayın",           // tr_tr
        "Ręcznie ustawia maksymalny rozmiar sterty Javy",       // pl_pl
        "Manually set the maximum Java heap size",              // en_us
    ];

    pub fn memory() -> &'static str {
        pick(&TABLE_MEMORY, active())
    }

    static TABLE_MEMORY: [&str; Lang::COUNT] = [
        "内存",     // zh_cn
        "記憶體",   // zh_tw
        "メモリ",   // ja_jp
        "메모리",   // ko_kr
        "Speicher", // de_de
        "Mémoire",  // fr_fr
        "Memoria",  // es_es
        "Memória",  // pt_br
        "Память",   // ru_ru
        "Bellek",   // tr_tr
        "Pamięć",   // pl_pl
        "Memory",   // en_us
    ];

    pub fn opens_the_instance_s_logs_folder() -> &'static str {
        pick(&TABLE_OPENS_THE_INSTANCE_S_LOGS_FOLDER, active())
    }

    static TABLE_OPENS_THE_INSTANCE_S_LOGS_FOLDER: [&str; Lang::COUNT] = [
        "打开实例的日志文件夹",                         // zh_cn
        "開啟實例的日誌資料夾",                         // zh_tw
        "インスタンスのログフォルダーを開きます",       // ja_jp
        "인스턴스의 로그 폴더를 엽니다",                // ko_kr
        "Öffnet den Log-Ordner der Instanz",            // de_de
        "Ouvre le dossier des journaux de l'instance",  // fr_fr
        "Abre la carpeta de registros de la instancia", // es_es
        "Abre a pasta de registros da instância",       // pt_br
        "Открывает папку логов экземпляра",             // ru_ru
        "Örneğin günlük klasörünü açar",                // tr_tr
        "Otwiera folder dzienników instancji",          // pl_pl
        "Opens the instance's logs folder",             // en_us
    ];

    pub fn quit_launcher_after_launching_game() -> &'static str {
        pick(&TABLE_QUIT_LAUNCHER_AFTER_LAUNCHING_GAME, active())
    }

    static TABLE_QUIT_LAUNCHER_AFTER_LAUNCHING_GAME: [&str; Lang::COUNT] = [
        "启动游戏后退出启动器",                         // zh_cn
        "啟動遊戲後離開啟動器",                         // zh_tw
        "ゲーム起動後にランチャーを終了",               // ja_jp
        "게임 실행 후 런처 종료",                       // ko_kr
        "Launcher nach Spielstart beenden",             // de_de
        "Quitter le lanceur après le lancement du jeu", // fr_fr
        "Cerrar el launcher tras iniciar el juego",     // es_es
        "Fechar o launcher após iniciar o jogo",        // pt_br
        "Закрывать лаунчер после запуска игры",         // ru_ru
        "Oyun başlatıldıktan sonra başlatıcıdan çık",   // tr_tr
        "Zamykaj launcher po uruchomieniu gry",         // pl_pl
        "Quit launcher after launching game",           // en_us
    ];

    pub fn remove_image() -> &'static str {
        pick(&TABLE_REMOVE_IMAGE, active())
    }

    static TABLE_REMOVE_IMAGE: [&str; Lang::COUNT] = [
        "移除图像",            // zh_cn
        "移除圖片",            // zh_tw
        "画像を削除",          // ja_jp
        "이미지 제거",         // ko_kr
        "Bild entfernen",      // de_de
        "Supprimer l'image",   // fr_fr
        "Eliminar imagen",     // es_es
        "Remover imagem",      // pt_br
        "Удалить изображение", // ru_ru
        "Resmi kaldır",        // tr_tr
        "Usuń obraz",          // pl_pl
        "Remove image",        // en_us
    ];

    pub fn repair_install() -> &'static str {
        pick(&TABLE_REPAIR_INSTALL, active())
    }

    static TABLE_REPAIR_INSTALL: [&str; Lang::COUNT] = [
        "修复安装",                // zh_cn
        "修復安裝",                // zh_tw
        "インストールを修復",      // ja_jp
        "설치 복구",               // ko_kr
        "Installation reparieren", // de_de
        "Réparer l'installation",  // fr_fr
        "Reparar la instalación",  // es_es
        "Reparar a instalação",    // pt_br
        "Восстановить установку",  // ru_ru
        "Kurulumu onar",           // tr_tr
        "Napraw instalację",       // pl_pl
        "Repair install",          // en_us
    ];

    pub fn reset_instance() -> &'static str {
        pick(&TABLE_RESET_INSTANCE, active())
    }

    static TABLE_RESET_INSTANCE: [&str; Lang::COUNT] = [
        "重置实例",                 // zh_cn
        "重設實例",                 // zh_tw
        "インスタンスをリセット",   // ja_jp
        "인스턴스 초기화",          // ko_kr
        "Instanz zurücksetzen",     // de_de
        "Réinitialiser l'instance", // fr_fr
        "Restablecer instancia",    // es_es
        "Redefinir instância",      // pt_br
        "Сбросить сборку",          // ru_ru
        "Örneği sıfırla",           // tr_tr
        "Resetuj instancję",        // pl_pl
        "Reset instance",           // en_us
    ];

    pub fn resetting_this_instance_will_lose_all_saves_resource_packs_and_other_game_data_only_instance_configuration_will_be_preserved()
    -> &'static str {
        pick(&TABLE_RESETTING_THIS_INSTANCE_WILL_LOSE_ALL_SAVES_RESOURCE_PACKS_AND_OTHER_GAME_DATA_ONLY_INSTANCE_CONFIGURATION_WILL_BE_PRESERVED, active())
    }

    static TABLE_RESETTING_THIS_INSTANCE_WILL_LOSE_ALL_SAVES_RESOURCE_PACKS_AND_OTHER_GAME_DATA_ONLY_INSTANCE_CONFIGURATION_WILL_BE_PRESERVED: [&str; Lang::COUNT] = [
        "一旦重置实例，该实例下的存档、材质包等一切游戏数据都将丢失，仅实例配置会被保留", // zh_cn
        "重設此實例會遺失所有存檔、資源包等遊戲資料，僅會保留實例設定", // zh_tw
        "このインスタンスをリセットすると、ワールド、リソースパック、その他のゲームデータが失われます。インスタンスの設定のみが保持されます", // ja_jp
        "이 인스턴스를 초기화하면 모든 월드, 리소스 팩 및 기타 게임 데이터가 손실되며 인스턴스 구성만 유지됩니다", // ko_kr
        "Beim Zurücksetzen dieser Instanz gehen alle Welten, Ressourcenpakete und anderen Spieldaten verloren. Nur die Instanzkonfiguration bleibt erhalten", // de_de
        "La réinitialisation de cette instance entraînera la perte de toutes les sauvegardes, packs de ressources et autres données de jeu. Seule la configuration de l'instance sera conservée", // fr_fr
        "Al restablecer esta instancia se perderán todas las partidas guardadas, los paquetes de recursos y otros datos del juego; solo se conservará la configuración de la instancia", // es_es
        "Ao redefinir esta instância, todos os mundos, pacotes de recursos e outros dados do jogo serão perdidos. Apenas a configuração da instância será preservada", // pt_br
        "При сбросе этой сборки будут утеряны все сохранения, ресурспаки и другие игровые данные. Сохранится только конфигурация сборки", // ru_ru
        "Bu örneğin sıfırlanması tüm kayıtları, kaynak paketlerini ve diğer oyun verilerini kaybettirir. Yalnızca örnek yapılandırması korunur", // tr_tr
        "Zresetowanie tej instancji spowoduje utratę wszystkich światów, paczek zasobów i innych danych gry. Zachowana zostanie wyłącznie konfiguracja instancji", // pl_pl
        "Resetting this instance will lose all saves, resource packs, and other game data. Only instance configuration will be preserved", // en_us
    ];

    pub fn selected() -> &'static str {
        pick(&TABLE_SELECTED, active())
    }

    static TABLE_SELECTED: [&str; Lang::COUNT] = [
        "已选择 {}",                 // zh_cn
        "已選擇 {}",                 // zh_tw
        "{} を選択中",               // ja_jp
        "{} 선택됨",                 // ko_kr
        "{} ausgewählt",             // de_de
        "Version sélectionnée : {}", // fr_fr
        "Seleccionada {}",           // es_es
        "Selecionada: {}",           // pt_br
        "Выбрано: {}",               // ru_ru
        "{} seçildi",                // tr_tr
        "Wybrano {}",                // pl_pl
        "Selected {}",               // en_us
    ];

    pub fn separated_by_semicolons_on_windows_colons_on_other_systems() -> &'static str {
        pick(
            &TABLE_SEPARATED_BY_SEMICOLONS_ON_WINDOWS_COLONS_ON_OTHER_SYSTEMS,
            active(),
        )
    }

    static TABLE_SEPARATED_BY_SEMICOLONS_ON_WINDOWS_COLONS_ON_OTHER_SYSTEMS: [&str; Lang::COUNT] = [
        "Windows 下用分号隔开，其他系统用冒号",     // zh_cn
        "Windows 下以分號分隔，其他系統以冒號分隔", // zh_tw
        "Windowsではセミコロン、その他のOSではコロンで区切ります", // ja_jp
        "Windows에서는 세미콜론(;), 그 외 운영체제에서는 콜론(:)으로 구분합니다", // ko_kr
        "Unter Windows durch Semikolons getrennt, auf anderen Systemen durch Doppelpunkte", // de_de
        "Séparés par des points-virgules sous Windows, des deux-points sur les autres systèmes", // fr_fr
        "Separadas por punto y coma en Windows y por dos puntos en otros sistemas", // es_es
        "Separados por ponto e vírgula no Windows e por dois-pontos nos demais sistemas", // pt_br
        "Разделяются точкой с запятой в Windows и двоеточием в других системах",    // ru_ru
        "Windows'ta noktalı virgül, diğer sistemlerde iki nokta ile ayrılır",       // tr_tr
        "W Windows oddzielane średnikami, w innych systemach dwukropkami",          // pl_pl
        "Separated by semicolons on Windows, colons on other systems",              // en_us
    ];

    pub fn set_background_image() -> &'static str {
        pick(&TABLE_SET_BACKGROUND_IMAGE, active())
    }

    static TABLE_SET_BACKGROUND_IMAGE: [&str; Lang::COUNT] = [
        "设置背景图像",                   // zh_cn
        "設定背景圖片",                   // zh_tw
        "背景画像を設定",                 // ja_jp
        "배경 이미지 설정",               // ko_kr
        "Hintergrundbild festlegen",      // de_de
        "Définir l'image de fond",        // fr_fr
        "Establecer imagen de fondo",     // es_es
        "Definir imagem de fundo",        // pt_br
        "Установить фоновое изображение", // ru_ru
        "Arka plan resmi ayarla",         // tr_tr
        "Ustaw obraz tła",                // pl_pl
        "Set background image",           // en_us
    ];

    pub fn skip_game_file_check() -> &'static str {
        pick(&TABLE_SKIP_GAME_FILE_CHECK, active())
    }

    static TABLE_SKIP_GAME_FILE_CHECK: [&str; Lang::COUNT] = [
        "跳过游戏文件检查",                            // zh_cn
        "略過遊戲檔案檢查",                            // zh_tw
        "ゲームファイルの検証をスキップ",              // ja_jp
        "게임 파일 검사 건너뛰기",                     // ko_kr
        "Prüfung der Spieldateien überspringen",       // de_de
        "Ignorer la vérification des fichiers du jeu", // fr_fr
        "Omitir verificación de archivos del juego",   // es_es
        "Ignorar verificação dos arquivos do jogo",    // pt_br
        "Пропускать проверку файлов игры",             // ru_ru
        "Oyun dosyası kontrolünü atla",                // tr_tr
        "Pomiń sprawdzanie plików gry",                // pl_pl
        "Skip game file check",                        // en_us
    ];

    pub fn use_instance_background_as_launcher_background() -> &'static str {
        pick(
            &TABLE_USE_INSTANCE_BACKGROUND_AS_LAUNCHER_BACKGROUND,
            active(),
        )
    }

    static TABLE_USE_INSTANCE_BACKGROUND_AS_LAUNCHER_BACKGROUND: [&str; Lang::COUNT] = [
        "在启动器背景使用实例背景",                              // zh_cn
        "將實例背景用作啟動器背景",                              // zh_tw
        "インスタンスの背景をランチャーの背景として使用",        // ja_jp
        "인스턴스 배경을 런처 배경으로 사용",                    // ko_kr
        "Instanzhintergrund als Launcher-Hintergrund verwenden", // de_de
        "Utiliser le fond de l'instance comme fond du lanceur",  // fr_fr
        "Usar el fondo de la instancia como fondo del launcher", // es_es
        "Usar o fundo da instância como fundo do launcher",      // pt_br
        "Использовать фон сборки как фон лаунчера",              // ru_ru
        "Örnek arka planını başlatıcı arka planı olarak kullan", // tr_tr
        "Użyj tła instancji jako tła launchera",                 // pl_pl
        "Use instance background as launcher background",        // en_us
    ];

    pub fn verifies_and_re_downloads_the_game_files_it_does_not_start_the_game() -> &'static str {
        pick(
            &TABLE_VERIFIES_AND_RE_DOWNLOADS_THE_GAME_FILES_IT_DOES_NOT_START_THE_GAME,
            active(),
        )
    }

    static TABLE_VERIFIES_AND_RE_DOWNLOADS_THE_GAME_FILES_IT_DOES_NOT_START_THE_GAME: [&str;
        Lang::COUNT] = [
        "校验并重新下载游戏文件，不会启动游戏", // zh_cn
        "校驗並重新下載遊戲檔案，不會啟動遊戲", // zh_tw
        "ゲームファイルを検証して再ダウンロードします。ゲームは起動しません", // ja_jp
        "게임 파일을 검사하고 다시 다운로드합니다. 게임은 시작하지 않습니다", // ko_kr
        "Überprüft und lädt die Spieldateien erneut herunter. Das Spiel wird nicht gestartet", // de_de
        "Vérifie et retélécharge les fichiers du jeu. Ne lance pas le jeu", // fr_fr
        "Verifica y vuelve a descargar los archivos del juego. No inicia el juego", // es_es
        "Verifica e baixa novamente os arquivos do jogo. Não inicia o jogo", // pt_br
        "Проверяет и заново скачивает файлы игры. Игра не запускается",     // ru_ru
        "Oyun dosyalarını doğrular ve yeniden indirir. Oyunu başlatmaz",    // tr_tr
        "Weryfikuje i ponownie pobiera pliki gry. Nie uruchamia gry",       // pl_pl
        "Verifies and re-downloads the game files. It does not start the game", // en_us
    ];

    pub fn view_game_logs() -> &'static str {
        pick(&TABLE_VIEW_GAME_LOGS, active())
    }

    static TABLE_VIEW_GAME_LOGS: [&str; Lang::COUNT] = [
        "查看游戏日志",                // zh_cn
        "檢視遊戲日誌",                // zh_tw
        "ゲームログを表示",            // ja_jp
        "게임 로그 보기",              // ko_kr
        "Spiellogs anzeigen",          // de_de
        "Voir les journaux du jeu",    // fr_fr
        "Ver registros del juego",     // es_es
        "Ver registros do jogo",       // pt_br
        "Просмотреть логи игры",       // ru_ru
        "Oyun günlüklerini görüntüle", // tr_tr
        "Zobacz dzienniki gry",        // pl_pl
        "View game logs",              // en_us
    ];

    pub fn w() -> &'static str {
        pick(&TABLE_W, active())
    }

    static TABLE_W: [&str; Lang::COUNT] = [
        "宽",    // zh_cn
        "寬",    // zh_tw
        "幅",    // ja_jp
        "너비",  // ko_kr
        "B",     // de_de
        "L",     // fr_fr
        "Ancho", // es_es
        "L",     // pt_br
        "Ш",     // ru_ru
        "G",     // tr_tr
        "S",     // pl_pl
        "W",     // en_us
    ];

    pub fn window_size() -> &'static str {
        pick(&TABLE_WINDOW_SIZE, active())
    }

    static TABLE_WINDOW_SIZE: [&str; Lang::COUNT] = [
        "窗口大小",             // zh_cn
        "視窗大小",             // zh_tw
        "ウィンドウサイズ",     // ja_jp
        "창 크기",              // ko_kr
        "Fenstergröße",         // de_de
        "Taille de la fenêtre", // fr_fr
        "Tamaño de la ventana", // es_es
        "Tamanho da janela",    // pt_br
        "Размер окна",          // ru_ru
        "Pencere boyutu",       // tr_tr
        "Rozmiar okna",         // pl_pl
        "Window size",          // en_us
    ];

    pub fn wrap_command() -> &'static str {
        pick(&TABLE_WRAP_COMMAND, active())
    }

    static TABLE_WRAP_COMMAND: [&str; Lang::COUNT] = [
        "包装命令",                 // zh_cn
        "包裝命令",                 // zh_tw
        "ラップコマンド",           // ja_jp
        "명령 감싸기",              // ko_kr
        "Wrapper-Befehl",           // de_de
        "Commande d'encapsulation", // fr_fr
        "Envolver comando",         // es_es
        "Comando wrapper",          // pt_br
        "Команда-обертка",          // ru_ru
        "Komutu sarmala",           // tr_tr
        "Opakuj polecenie",         // pl_pl
        "Wrap command",             // en_us
    ];

    pub fn use_system_glfw() -> &'static str {
        pick(&TABLE_USE_SYSTEM_GLFW, active())
    }

    static TABLE_USE_SYSTEM_GLFW: [&str; Lang::COUNT] = [
        "使用系统 GLFW",                    // zh_cn
        "使用系統 GLFW",                    // zh_tw
        "システムの GLFW を使用",           // ja_jp
        "시스템 GLFW 사용",                 // ko_kr
        "System-GLFW verwenden",            // de_de
        "Utiliser le GLFW du système",      // fr_fr
        "Usar GLFW del sistema",            // es_es
        "Usar GLFW do sistema",             // pt_br
        "Использовать системный GLFW",      // ru_ru
        "Sistem GLFW kütüphanesini kullan", // tr_tr
        "Użyj systemowego GLFW",            // pl_pl
        "Use system GLFW",                  // en_us
    ];

    pub fn use_system_glfw_description() -> &'static str {
        pick(&TABLE_USE_SYSTEM_GLFW_DESCRIPTION, active())
    }

    static TABLE_USE_SYSTEM_GLFW_DESCRIPTION: [&str; Lang::COUNT] = [
        "通过 -Dorg.lwjgl.glfw.libname 指向系统安装的 GLFW 动态库", // zh_cn
        "透過 -Dorg.lwjgl.glfw.libname 指向系統安裝的 GLFW 動態庫", // zh_tw
        "-Dorg.lwjgl.glfw.libname でシステムにインストールされた GLFW を使用します", // ja_jp
        "-Dorg.lwjgl.glfw.libname을 통해 시스템에 설치된 GLFW를 사용합니다", // ko_kr
        "Verwendet das systemweite GLFW über -Dorg.lwjgl.glfw.libname", // de_de
        "Utilise le GLFW installé sur le système via -Dorg.lwjgl.glfw.libname", // fr_fr
        "Apunta al GLFW instalado en el sistema mediante -Dorg.lwjgl.glfw.libname", // es_es
        "Usa o GLFW instalado no sistema via -Dorg.lwjgl.glfw.libname", // pt_br
        "Использует системную библиотеку GLFW через -Dorg.lwjgl.glfw.libname", // ru_ru
        "-Dorg.lwjgl.glfw.libname ile sistemde kurulu GLFW kütüphanesini kullanır", // tr_tr
        "Wskazuje systemową bibliotekę GLFW przez -Dorg.lwjgl.glfw.libname", // pl_pl
        "Points LWJGL to the system-installed GLFW library via -Dorg.lwjgl.glfw.libname", // en_us
    ];

    pub fn use_system_openal() -> &'static str {
        pick(&TABLE_USE_SYSTEM_OPENAL, active())
    }

    static TABLE_USE_SYSTEM_OPENAL: [&str; Lang::COUNT] = [
        "使用系统 OpenAL",                    // zh_cn
        "使用系統 OpenAL",                    // zh_tw
        "システムの OpenAL を使用",           // ja_jp
        "시스템 OpenAL 사용",                 // ko_kr
        "System-OpenAL verwenden",            // de_de
        "Utiliser l'OpenAL du système",       // fr_fr
        "Usar OpenAL del sistema",            // es_es
        "Usar OpenAL do sistema",             // pt_br
        "Использовать системный OpenAL",      // ru_ru
        "Sistem OpenAL kütüphanesini kullan", // tr_tr
        "Użyj systemowego OpenAL",            // pl_pl
        "Use system OpenAL",                  // en_us
    ];

    pub fn use_system_openal_description() -> &'static str {
        pick(&TABLE_USE_SYSTEM_OPENAL_DESCRIPTION, active())
    }

    static TABLE_USE_SYSTEM_OPENAL_DESCRIPTION: [&str; Lang::COUNT] = [
        "通过 -Dorg.lwjgl.openal.libname 指向系统安装的 OpenAL 动态库", // zh_cn
        "透過 -Dorg.lwjgl.openal.libname 指向系統安裝的 OpenAL 動態庫", // zh_tw
        "-Dorg.lwjgl.openal.libname でシステムにインストールされた OpenAL を使用します", // ja_jp
        "-Dorg.lwjgl.openal.libname을 통해 시스템에 설치된 OpenAL을 사용합니다", // ko_kr
        "Verwendet das systemweite OpenAL über -Dorg.lwjgl.openal.libname", // de_de
        "Utilise l'OpenAL installé sur le système via -Dorg.lwjgl.openal.libname", // fr_fr
        "Apunta al OpenAL instalado en el sistema mediante -Dorg.lwjgl.openal.libname", // es_es
        "Usa o OpenAL instalado no sistema via -Dorg.lwjgl.openal.libname", // pt_br
        "Использует системную библиотеку OpenAL через -Dorg.lwjgl.openal.libname", // ru_ru
        "-Dorg.lwjgl.openal.libname ile sistemde kurulu OpenAL kütüphanesini kullanır", // tr_tr
        "Wskazuje systemową bibliotekę OpenAL przez -Dorg.lwjgl.openal.libname", // pl_pl
        "Points LWJGL to the system-installed OpenAL library via -Dorg.lwjgl.openal.libname", // en_us
    ];

    pub fn custom_native_library_dir() -> &'static str {
        pick(&TABLE_CUSTOM_NATIVE_LIBRARY_DIR, active())
    }

    static TABLE_CUSTOM_NATIVE_LIBRARY_DIR: [&str; Lang::COUNT] = [
        "自定义原生库目录",                         // zh_cn
        "自訂原生函式庫目錄",                       // zh_tw
        "カスタムネイティブライブラリディレクトリ", // ja_jp
        "사용자 지정 네이티브 라이브러리 디렉터리", // ko_kr
        "Benutzerdefiniertes Native-Verzeichnis",   // de_de
        "Répertoire de bibliothèques natives",      // fr_fr
        "Directorio de bibliotecas nativas",        // es_es
        "Diretório de bibliotecas nativas",         // pt_br
        "Каталог нативных библиотек",               // ru_ru
        "Özel yerel kütüphane dizini",              // tr_tr
        "Własny katalog bibliotek natywnych",       // pl_pl
        "Custom native library directory",          // en_us
    ];

    pub fn custom_native_library_dir_description() -> &'static str {
        pick(&TABLE_CUSTOM_NATIVE_LIBRARY_DIR_DESCRIPTION, active())
    }

    static TABLE_CUSTOM_NATIVE_LIBRARY_DIR_DESCRIPTION: [&str; Lang::COUNT] = [
        "注入 -Dorg.lwjgl.librarypath 并前置到 java.library.path", // zh_cn
        "注入 -Dorg.lwjgl.librarypath 並前置到 java.library.path", // zh_tw
        "-Dorg.lwjgl.librarypath と java.library.path の先頭に追加します", // ja_jp
        "-Dorg.lwjgl.librarypath를 설정하고 java.library.path 앞에 추가합니다", // ko_kr
        "Setzt -Dorg.lwjgl.librarypath und stellt es java.library.path voran", // de_de
        "Définit -Dorg.lwjgl.librarypath et l'ajoute avant java.library.path", // fr_fr
        "Establece -Dorg.lwjgl.librarypath y lo antepone a java.library.path", // es_es
        "Define -Dorg.lwjgl.librarypath e adiciona antes de java.library.path", // pt_br
        "Задаёт -Dorg.lwjgl.librarypath и добавляет путь в начало java.library.path", // ru_ru
        "-Dorg.lwjgl.librarypath ayarlar ve java.library.path başına ekler", // tr_tr
        "Ustawia -Dorg.lwjgl.librarypath i dodaje na początek java.library.path", // pl_pl
        "Sets -Dorg.lwjgl.librarypath and prepends it to java.library.path", // en_us
    ];

    pub fn disable_auto_lwjgl_patch() -> &'static str {
        pick(&TABLE_DISABLE_AUTO_LWJGL_PATCH, active())
    }

    static TABLE_DISABLE_AUTO_LWJGL_PATCH: [&str; Lang::COUNT] = [
        "禁用自动 LWJGL 补丁",                      // zh_cn
        "停用自動 LWJGL 修補",                      // zh_tw
        "自動 LWJGL パッチを無効化",                // ja_jp
        "자동 LWJGL 패치 비활성화",                 // ko_kr
        "Automatischen LWJGL-Patch deaktivieren",   // de_de
        "Désactiver le patch LWJGL automatique",    // fr_fr
        "Desactivar parche automático de LWJGL",    // es_es
        "Desativar patch automático do LWJGL",      // pt_br
        "Отключить автопатч LWJGL",                 // ru_ru
        "Otomatik LWJGL yamasını devre dışı bırak", // tr_tr
        "Wyłącz automatyczną łatkę LWJGL",          // pl_pl
        "Disable automatic LWJGL patching",         // en_us
    ];

    pub fn disable_auto_lwjgl_patch_description() -> &'static str {
        pick(&TABLE_DISABLE_AUTO_LWJGL_PATCH_DESCRIPTION, active())
    }

    static TABLE_DISABLE_AUTO_LWJGL_PATCH_DESCRIPTION: [&str; Lang::COUNT] = [
        "跳过针对 ARM Linux 和 FreeBSD 的原生库自动替换，按原始 version.json 启动", // zh_cn
        "跳過針對 ARM Linux 和 FreeBSD 的原生函式庫自動替換，按原始 version.json 啟動", // zh_tw
        "ARM Linux / FreeBSD 向けのネイティブ自動置換を行わず元の version.json を使用します", // ja_jp
        "ARM Linux 및 FreeBSD용 네이티브 자동 교체를 건너뛰고 원본 version.json을 사용합니다", // ko_kr
        "Überspringt automatische LWJGL-Ersetzungen für ARM-Linux und FreeBSD", // de_de
        "Ignore le remplacement automatique de LWJGL pour ARM Linux et FreeBSD", // fr_fr
        "Omite el reemplazo automático de LWJGL para ARM Linux y FreeBSD",      // es_es
        "Ignora a substituição automática do LWJGL para ARM Linux e FreeBSD",   // pt_br
        "Отключает автоматическую подмену LWJGL для ARM Linux и FreeBSD",       // ru_ru
        "ARM Linux ve FreeBSD için otomatik LWJGL değişimini atlar",            // tr_tr
        "Pomija automatyczną podmianę LWJGL dla ARM Linux i FreeBSD",           // pl_pl
        "Skips automatic LWJGL native substitution on ARM Linux and FreeBSD",   // en_us
    ];
}
