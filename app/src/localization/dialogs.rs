// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The confirmations and the two install dialogs

/// ConfirmCancelTask strings.
pub mod confirm_cancel_task {
    use super::super::{Lang, active, pick};

    pub fn keep_waiting() -> &'static str {
        pick(&TABLE_KEEP_WAITING, active())
    }

    static TABLE_KEEP_WAITING: [&str; Lang::COUNT] = [
        "继续等待",             // zh_cn
        "繼續等待",             // zh_tw
        "待機を続ける",         // ja_jp
        "계속 기다리기",        // ko_kr
        "Weiter warten",        // de_de
        "Continuer d'attendre", // fr_fr
        "Seguir esperando",     // es_es
        "Continuar esperando",  // pt_br
        "Продолжить ожидание",  // ru_ru
        "Beklemeye devam et",   // tr_tr
        "Czekaj dalej",         // pl_pl
        "Keep waiting",         // en_us
    ];

    pub fn stop_task() -> &'static str {
        pick(&TABLE_STOP_TASK, active())
    }

    static TABLE_STOP_TASK: [&str; Lang::COUNT] = [
        "终止任务",          // zh_cn
        "終止任務",          // zh_tw
        "タスクを停止",      // ja_jp
        "작업 중지",         // ko_kr
        "Aufgabe beenden",   // de_de
        "Arrêter la tâche",  // fr_fr
        "Detener tarea",     // es_es
        "Parar tarefa",      // pt_br
        "Остановить задачу", // ru_ru
        "Görevi durdur",     // tr_tr
        "Zatrzymaj zadanie", // pl_pl
        "Stop task",         // en_us
    ];

    pub fn stop_the_task() -> &'static str {
        pick(&TABLE_STOP_THE_TASK, active())
    }

    static TABLE_STOP_THE_TASK: [&str; Lang::COUNT] = [
        "确定要终止任务吗？",     // zh_cn
        "確定要終止任務嗎？",     // zh_tw
        "タスクを停止しますか？", // ja_jp
        "작업을 중지할까요?",     // ko_kr
        "Aufgabe beenden?",       // de_de
        "Arrêter la tâche ?",     // fr_fr
        "¿Detener la tarea?",     // es_es
        "Parar a tarefa?",        // pt_br
        "Остановить задачу?",     // ru_ru
        "Görev durdurulsun mu?",  // tr_tr
        "Zatrzymać zadanie?",     // pl_pl
        "Stop the task?",         // en_us
    ];
}

/// ConfirmDeleteAccount strings.
pub mod confirm_delete_account {
    use super::super::{Lang, active, pick};

    pub fn confirm_delete() -> &'static str {
        pick(&TABLE_CONFIRM_DELETE, active())
    }

    static TABLE_CONFIRM_DELETE: [&str; Lang::COUNT] = [
        "确认删除",                 // zh_cn
        "確認刪除",                 // zh_tw
        "削除する",                 // ja_jp
        "삭제 확인",                // ko_kr
        "Löschen bestätigen",       // de_de
        "Confirmer la suppression", // fr_fr
        "Confirmar eliminación",    // es_es
        "Confirmar exclusão",       // pt_br
        "Подтвердить удаление",     // ru_ru
        "Silmeyi onayla",           // tr_tr
        "Potwierdź usunięcie",      // pl_pl
        "Confirm delete",           // en_us
    ];

    pub fn delete_the_account() -> &'static str {
        pick(&TABLE_DELETE_THE_ACCOUNT, active())
    }

    static TABLE_DELETE_THE_ACCOUNT: [&str; Lang::COUNT] = [
        "是否确认删除档案「{}」？",         // zh_cn
        "是否確認刪除檔案「{}」？",         // zh_tw
        "アカウント「{}」を削除しますか？", // ja_jp
        "계정 「{}」을(를) 삭제할까요?",    // ko_kr
        "Konto「{}」löschen?",              // de_de
        "Supprimer le compte「{}」?",       // fr_fr
        "¿Eliminar la cuenta「{}」?",       // es_es
        "Excluir a conta「{}」?",           // pt_br
        "Удалить аккаунт「{}」?",           // ru_ru
        "「{}」hesabı silinsin mi?",        // tr_tr
        "Usunąć konto「{}」?",              // pl_pl
        "Delete the account「{}」?",        // en_us
    ];

    pub fn the_locally_stored_credentials_will_be_removed_the_account_itself_is_not_affected()
    -> &'static str {
        pick(&TABLE_THE_LOCALLY_STORED_CREDENTIALS_WILL_BE_REMOVED_THE_ACCOUNT_ITSELF_IS_NOT_AFFECTED, active())
    }

    static TABLE_THE_LOCALLY_STORED_CREDENTIALS_WILL_BE_REMOVED_THE_ACCOUNT_ITSELF_IS_NOT_AFFECTED: [&str; Lang::COUNT] = [
        "此操作将移除本地存储的帐户凭证，但不会影响该帐户本身", // zh_cn
        "此操作將移除本地儲存的帳戶憑證，但不會影響該帳戶本身", // zh_tw
        "ローカルに保存された資格情報を削除します。アカウント自体には影響しません", // ja_jp
        "로컬에 저장된 자격 증명이 제거됩니다. 계정 자체에는 영향이 없습니다", // ko_kr
        "Die lokal gespeicherten Anmeldedaten werden entfernt. Das Konto selbst bleibt unberührt", // de_de
        "Les identifiants stockés localement seront supprimés. Le compte lui-même n'est pas affecté", // fr_fr
        "Se eliminarán las credenciales guardadas localmente. La cuenta en sí no se ve afectada", // es_es
        "As credenciais armazenadas localmente serão removidas. A conta em si não é afetada", // pt_br
        "Локально сохранённые учётные данные будут удалены. Сам аккаунт не затрагивается", // ru_ru
        "Yerel olarak saklanan kimlik bilgileri kaldırılır. Hesabın kendisi etkilenmez", // tr_tr
        "Lokalnie zapisane dane logowania zostaną usunięte. Samo konto nie zostanie zmienione", // pl_pl
        "The locally stored credentials will be removed. The account itself is not affected", // en_us
    ];

    pub fn wait_a_moment() -> &'static str {
        pick(&TABLE_WAIT_A_MOMENT, active())
    }

    static TABLE_WAIT_A_MOMENT: [&str; Lang::COUNT] = [
        "稍等一下…",             // zh_cn
        "稍等一下…",             // zh_tw
        "少々お待ちください…",   // ja_jp
        "잠시만 기다려 주세요…", // ko_kr
        "Einen Moment…",         // de_de
        "Un instant…",           // fr_fr
        "Un momento…",           // es_es
        "Um momento…",           // pt_br
        "Подождите…",            // ru_ru
        "Bir saniye…",           // tr_tr
        "Chwileczkę…",           // pl_pl
        "Wait a moment…",        // en_us
    ];
}

/// ConfirmDeleteInstance strings.
pub mod confirm_delete_instance {
    use super::super::{Lang, active, pick};

    pub fn cancel() -> &'static str {
        pick(&TABLE_CANCEL, active())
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

    pub fn confirm_delete_instance() -> &'static str {
        pick(&TABLE_CONFIRM_DELETE_INSTANCE, active())
    }

    static TABLE_CONFIRM_DELETE_INSTANCE: [&str; Lang::COUNT] = [
        "是否确认删除此实例？实例下存档、资源包、Mod 等文件也将永久丢失 (真的很久！)", // zh_cn
        "是否確認刪除此實例？實例下存檔、資源包、Mod 等檔案也將永久遺失 (真的很久！)", // zh_tw
        "このインスタンスを削除してもよろしいですか？セーブデータ、リソースパック、Mod などのファイルも完全に失われます（本当に長い！）", // ja_jp
        "이 인스턴스를 삭제하시겠습니까? 세이브 데이터, 리소스 팩, 모드 등의 파일도 영구적으로 사라집니다 (정말 오래 걸립니다!)", // ko_kr
        "Möchtest du diese Instanz wirklich löschen? Speicherstände, Ressourcenpakete, Mods und die anderen Dateien der Instanz gehen dabei dauerhaft verloren (das dauert wirklich lange!)", // de_de
        "Voulez-vous vraiment supprimer cette instance ? Les sauvegardes, les packs de ressources, les mods et les autres fichiers de l'instance seront définitivement perdus (cela prend vraiment du temps !)", // fr_fr
        "¿Seguro que quieres eliminar esta instancia? Las partidas, los paquetes de recursos, los mods y los demás archivos de la instancia se perderán para siempre (¡de verdad tarda mucho!)", // es_es
        "Tem certeza de que deseja excluir esta instância? Saves, pacotes de recursos, mods e os demais arquivos da instância serão perdidos para sempre (demora mesmo!)", // pt_br
        "Вы уверены, что хотите удалить этот экземпляр? Сохранения, ресурспаки, моды и остальные файлы экземпляра будут потеряны навсегда (это действительно долго!)", // ru_ru
        "Bu örneği silmek istediğinizden emin misiniz? Örnek altındaki kayıtlar, kaynak paketleri, modlar ve diğer dosyalar da kalıcı olarak kaybolacak (gerçekten çok uzun sürüyor!)", // tr_tr
        "Czy na pewno chcesz usunąć tę instancję? Zapisy, paczki zasobów, mody i pozostałe pliki instancji również zostaną trwale utracone (to naprawdę potrwa!)", // pl_pl
        "Are you sure you want to delete this instance? Saves, resource packs, mods and the other files under it will be lost permanently (it really does take a while!)", // en_us
    ];

    pub fn confirm_delete() -> &'static str {
        pick(&TABLE_CONFIRM_DELETE, active())
    }

    static TABLE_CONFIRM_DELETE: [&str; Lang::COUNT] = [
        "确认删除",                 // zh_cn
        "確認刪除",                 // zh_tw
        "削除を確認",               // ja_jp
        "삭제 확인",                // ko_kr
        "Löschen bestätigen",       // de_de
        "Confirmer la suppression", // fr_fr
        "Confirmar eliminación",    // es_es
        "Confirmar exclusão",       // pt_br
        "Подтвердить удаление",     // ru_ru
        "Silmeyi onayla",           // tr_tr
        "Potwierdź usunięcie",      // pl_pl
        "Confirm delete",           // en_us
    ];
}

/// ConfirmDeleteSave strings.
pub mod confirm_delete_save {
    use super::super::{Lang, active, pick};

    pub fn delete_save_warning() -> &'static str {
        pick(&TABLE_DELETE_SAVE_WARNING, active())
    }

    static TABLE_DELETE_SAVE_WARNING: [&str; Lang::COUNT] = [
        "存档文件夹将永久删除，这是最后的反悔机会", // zh_cn
        "存檔資料夾將永久刪除，這是最後的反悔機會", // zh_tw
        "セーブフォルダは完全に削除されます。これは最後の一度です", // ja_jp
        "세이브 폴더가 영구적으로 삭제됩니다. 마지막으로 취소할 수 있는 기회입니다", // ko_kr
        "Der Speicherordner wird endgültig gelöscht — dies ist deine letzte Chance, es dir anders zu überlegen", // de_de
        "Le dossier de sauvegarde sera définitivement supprimé — c'est ta dernière chance de changer d'avis", // fr_fr
        "La carpeta de la partida se eliminará de forma permanente: esta es tu última oportunidad de arrepentirte", // es_es
        "A pasta do salvamento será excluída permanentemente — esta é sua última chance de mudar de ideia", // pt_br
        "Папка сохранения будет удалена безвозвратно — это последняя возможность передумать", // ru_ru
        "Kayıt klasörü kalıcı olarak silinecek — fikrini değiştirmek için son şansın", // tr_tr
        "Folder zapisu zostanie trwale usunięty — to ostatnia szansa na zmianę zdania", // pl_pl
        "The save folder will be deleted permanently — this is your last chance to change your mind", // en_us
    ];

    pub fn confirm_delete_save() -> &'static str {
        pick(&TABLE_CONFIRM_DELETE_SAVE, active())
    }

    static TABLE_CONFIRM_DELETE_SAVE: [&str; Lang::COUNT] = [
        "是否确认删除存档「{}」？",                 // zh_cn
        "是否確認刪除存檔「{}」？",                 // zh_tw
        "セーブ「{}」を削除してもよろしいですか？", // ja_jp
        "세ave 「{}」을(를) 삭제할까요?",           // ko_kr
        "Speicherstand „{}“ löschen?",              // de_de
        "Supprimer la sauvegarde « {} » ?",         // fr_fr
        "¿Eliminar la partida «{}»?",               // es_es
        "Excluir o salvamento “{}”?",               // pt_br
        "Удалить сохранение «{}»?",                 // ru_ru
        "“{}” kaydı silinsin mi?",                  // tr_tr
        "Usunąć zapis „{}”?",                       // pl_pl
        "Delete the save “{}”?",                    // en_us
    ];

    pub fn confirm_delete() -> &'static str {
        pick(&TABLE_CONFIRM_DELETE, active())
    }

    static TABLE_CONFIRM_DELETE: [&str; Lang::COUNT] = [
        "确认删除",                 // zh_cn
        "確認刪除",                 // zh_tw
        "削除する",                 // ja_jp
        "삭제 확인",                // ko_kr
        "Löschen bestätigen",       // de_de
        "Confirmer la suppression", // fr_fr
        "Confirmar el borrado",     // es_es
        "Confirmar exclusão",       // pt_br
        "Подтвердить удаление",     // ru_ru
        "Silmeyi onayla",           // tr_tr
        "Potwierdź usunięcie",      // pl_pl
        "Confirm delete",           // en_us
    ];

    pub fn wait_a_moment() -> &'static str {
        pick(&TABLE_WAIT_A_MOMENT, active())
    }

    static TABLE_WAIT_A_MOMENT: [&str; Lang::COUNT] = [
        "稍等一下...",         // zh_cn
        "稍等一下...",         // zh_tw
        "少しだけ待って…",     // ja_jp
        "잠시만 기다려요…",    // ko_kr
        "Warte kurz…",         // de_de
        "Attends un instant…", // fr_fr
        "Espera un momento…",  // es_es
        "Espere um momento…",  // pt_br
        "Подождите…",          // ru_ru
        "Biraz bekle…",        // tr_tr
        "Chwilka…",            // pl_pl
        "Wait a moment…",      // en_us
    ];
}

/// ConfirmQuitApp strings.
pub mod confirm_quit_app {
    use super::super::{Lang, active, pick};

    pub fn last_chance() -> &'static str {
        pick(&TABLE_LAST_CHANCE, active())
    }

    static TABLE_LAST_CHANCE: [&str; Lang::COUNT] = [
        "最后的反悔机会",                                          // zh_cn
        "最後的反悔機會",                                          // zh_tw
        "これは最後の一度です",                                    // ja_jp
        "마지막으로 취소할 수 있는 기회입니다",                    // ko_kr
        "Das ist deine letzte Chance, es dir anders zu überlegen", // de_de
        "C'est ta dernière chance de changer d'avis",              // fr_fr
        "Esta es tu última oportunidad de arrepentirte",           // es_es
        "Esta é sua última chance de mudar de ideia",              // pt_br
        "Это последняя возможность передумать",                    // ru_ru
        "Fikrini değiştirmek için son şansın",                     // tr_tr
        "To ostatnia szansa na zmianę zdania",                     // pl_pl
        "This is your last chance to change your mind",            // en_us
    ];

    pub fn confirm_quit() -> &'static str {
        pick(&TABLE_CONFIRM_QUIT, active())
    }

    static TABLE_CONFIRM_QUIT: [&str; Lang::COUNT] = [
        "正在进行的任务将被中止，你确定要退出吗？", // zh_cn
        "正在進行的任務將被中止，你確定要退出嗎？", // zh_tw
        "実行中のタスクは中止されます。終了してもよろしいですか？", // ja_jp
        "진행 중인 작업이 중단됩니다. 종료하시겠습니까?", // ko_kr
        "Die laufende Aufgabe wird abgebrochen. Willst du das wirklich beenden?", // de_de
        "La tâche en cours sera interrompue. Es-tu sûr de vouloir quitter ?", // fr_fr
        "La tarea en curso se interrumpirá. ¿Seguro que quieres salir?", // es_es
        "A tarefa em andamento será interrompida. Tem certeza de que deseja sair?", // pt_br
        "Текущая задача будет прервана. Вы уверены, что хотите выйти?", // ru_ru
        "Devam eden görev iptal edilecek. Çıkmak istediğinizden emin misiniz?", // tr_tr
        "Trwające zadanie zostanie przerwane. Czy na pewno chcesz wyjść?", // pl_pl
        "The task in progress will be aborted. Are you sure you want to quit?", // en_us
    ];

    pub fn wait_a_moment() -> &'static str {
        pick(&TABLE_WAIT_A_MOMENT, active())
    }

    static TABLE_WAIT_A_MOMENT: [&str; Lang::COUNT] = [
        "稍等一下...",         // zh_cn
        "稍等一下...",         // zh_tw
        "少しだけ待って…",     // ja_jp
        "잠시만 기다려요…",    // ko_kr
        "Warte kurz…",         // de_de
        "Attends un instant…", // fr_fr
        "Espera un momento…",  // es_es
        "Espere um momento…",  // pt_br
        "Подождите…",          // ru_ru
        "Biraz bekle…",        // tr_tr
        "Chwilka…",            // pl_pl
        "Wait a moment…",      // en_us
    ];

    pub fn let_me_out() -> &'static str {
        pick(&TABLE_LET_ME_OUT, active())
    }

    static TABLE_LET_ME_OUT: [&str; Lang::COUNT] = [
        "让我出去！",           // zh_cn
        "讓我出去！",           // zh_tw
        "閉じさせて！",         // ja_jp
        "나가게 해 주세요!",    // ko_kr
        "Lass mich raus!",      // de_de
        "Laissez-moi sortir !", // fr_fr
        "¡Déjame salir!",       // es_es
        "Me deixa sair!",       // pt_br
        "Выпустите меня!",      // ru_ru
        "Beni çıkar!",          // tr_tr
        "Wypuśćcie mnie!",      // pl_pl
        "Let me out!",          // en_us
    ];
}

/// ConfirmStopGame strings.
pub mod confirm_stop_game {
    use super::super::{Lang, active, pick};

    pub fn keep_playing() -> &'static str {
        pick(&TABLE_KEEP_PLAYING, active())
    }

    static TABLE_KEEP_PLAYING: [&str; Lang::COUNT] = [
        "继续游戏",          // zh_cn
        "繼續遊戲",          // zh_tw
        "ゲームを続ける",    // ja_jp
        "계속 플레이",       // ko_kr
        "Weiterspielen",     // de_de
        "Continuer à jouer", // fr_fr
        "Seguir jugando",    // es_es
        "Continuar jogando", // pt_br
        "Продолжить игру",   // ru_ru
        "Oynamaya devam et", // tr_tr
        "Kontynuuj grę",     // pl_pl
        "Keep playing",      // en_us
    ];

    pub fn stop_game() -> &'static str {
        pick(&TABLE_STOP_GAME, active())
    }

    static TABLE_STOP_GAME: [&str; Lang::COUNT] = [
        "停止游戏",        // zh_cn
        "停止遊戲",        // zh_tw
        "ゲームを停止",    // ja_jp
        "게임 중지",       // ko_kr
        "Spiel beenden",   // de_de
        "Arrêter le jeu",  // fr_fr
        "Detener juego",   // es_es
        "Parar jogo",      // pt_br
        "Остановить игру", // ru_ru
        "Oyunu durdur",    // tr_tr
        "Zatrzymaj grę",   // pl_pl
        "Stop game",       // en_us
    ];

    pub fn stop_the_running_game() -> &'static str {
        pick(&TABLE_STOP_THE_RUNNING_GAME, active())
    }

    static TABLE_STOP_THE_RUNNING_GAME: [&str; Lang::COUNT] = [
        "停止正在运行的游戏？",            // zh_cn
        "停止正在執行的遊戲？",            // zh_tw
        "実行中のゲームを停止しますか？",  // ja_jp
        "실행 중인 게임을 중지할까요?",    // ko_kr
        "Laufendes Spiel beenden?",        // de_de
        "Arrêter le jeu en cours ?",       // fr_fr
        "¿Detener el juego en ejecución?", // es_es
        "Parar o jogo em execução?",       // pt_br
        "Остановить запущенную игру?",     // ru_ru
        "Çalışan oyun durdurulsun mu?",    // tr_tr
        "Zatrzymać uruchomioną grę?",      // pl_pl
        "Stop the running game?",          // en_us
    ];

    pub fn this_may_corrupt_your_game_data_only_use_it_when_minecraft_is_stuck() -> &'static str {
        pick(
            &TABLE_THIS_MAY_CORRUPT_YOUR_GAME_DATA_ONLY_USE_IT_WHEN_MINECRAFT_IS_STUCK,
            active(),
        )
    }

    static TABLE_THIS_MAY_CORRUPT_YOUR_GAME_DATA_ONLY_USE_IT_WHEN_MINECRAFT_IS_STUCK: [&str;
        Lang::COUNT] = [
        "这可能会导致你的游戏数据损坏，仅应在 Minecraft 异常卡死时使用。", // zh_cn
        "這可能會導致你的遊戲資料損壞，僅應在 Minecraft 異常卡死時使用。", // zh_tw
        "ゲームデータが破損する可能性があります。Minecraft が異常にフリーズした場合にのみ使用してください。", // ja_jp
        "게임 데이터가 손상될 수 있습니다. Minecraft가 비정상적으로 멈춘 경우에만 사용하세요.", // ko_kr
        "Dies kann deine Spieldaten beschädigen. Nur verwenden, wenn Minecraft nicht mehr reagiert.", // de_de
        "Cela peut corrompre les données de votre jeu. À utiliser uniquement si Minecraft est bloqué.", // fr_fr
        "Esto puede dañar los datos de tu juego. Úsalo solo cuando Minecraft se quede bloqueado.", // es_es
        "Isso pode corromper os dados do seu jogo. Use apenas quando o Minecraft travar.", // pt_br
        "Это может повредить данные игры. Используйте только если Minecraft завис.",       // ru_ru
        "Bu, oyun verilerinize zarar verebilir. Yalnızca Minecraft takıldığında kullanın.", // tr_tr
        "Może to uszkodzić dane gry. Używaj tylko wtedy, gdy Minecraft się zawiesi.",      // pl_pl
        "This may corrupt your game data. Only use it when Minecraft is stuck.",           // en_us
    ];
}

/// LicensesDialog strings.
pub mod licenses_dialog {
    use super::super::{Lang, active, pick};

    pub fn license_not_declared() -> &'static str {
        pick(&TABLE_LICENSE_NOT_DECLARED, active())
    }

    static TABLE_LICENSE_NOT_DECLARED: [&str; Lang::COUNT] = [
        "未声明许可证",               // zh_cn
        "未宣告授權條款",             // zh_tw
        "ライセンスが未記載",         // ja_jp
        "라이선스 미표기",            // ko_kr
        "Lizenz nicht angegeben",     // de_de
        "Licence non déclarée",       // fr_fr
        "Licencia no declarada",      // es_es
        "Licença não declarada",      // pt_br
        "Лицензия не указана",        // ru_ru
        "Lisans belirtilmemiş",       // tr_tr
        "Nie zadeklarowano licencji", // pl_pl
        "License not declared",       // en_us
    ];
}

/// RestartRequired strings.
pub mod restart_required {
    use super::super::{Lang, active, pick};

    pub fn later() -> &'static str {
        pick(&TABLE_LATER, active())
    }

    static TABLE_LATER: [&str; Lang::COUNT] = [
        "稍后",       // zh_cn
        "稍後",       // zh_tw
        "後で",       // ja_jp
        "나중에",     // ko_kr
        "Später",     // de_de
        "Plus tard",  // fr_fr
        "Más tarde",  // es_es
        "Mais tarde", // pt_br
        "Позже",      // ru_ru
        "Daha sonra", // tr_tr
        "Później",    // pl_pl
        "Later",      // en_us
    ];

    pub fn restart_now() -> &'static str {
        pick(&TABLE_RESTART_NOW, active())
    }

    static TABLE_RESTART_NOW: [&str; Lang::COUNT] = [
        "立即重启",               // zh_cn
        "立即重新啟動",           // zh_tw
        "今すぐ再起動",           // ja_jp
        "지금 재시작",            // ko_kr
        "Jetzt neu starten",      // de_de
        "Redémarrer maintenant",  // fr_fr
        "Reiniciar ahora",        // es_es
        "Reiniciar agora",        // pt_br
        "Перезапустить сейчас",   // ru_ru
        "Şimdi yeniden başlat",   // tr_tr
        "Uruchom ponownie teraz", // pl_pl
        "Restart now",            // en_us
    ];

    pub fn restart_required() -> &'static str {
        pick(&TABLE_RESTART_REQUIRED, active())
    }

    static TABLE_RESTART_REQUIRED: [&str; Lang::COUNT] = [
        "需要重启",                      // zh_cn
        "需要重新啟動",                  // zh_tw
        "再起動が必要です",              // ja_jp
        "재시작 필요",                   // ko_kr
        "Neustart erforderlich",         // de_de
        "Redémarrage requis",            // fr_fr
        "Reinicio necesario",            // es_es
        "Reinicialização necessária",    // pt_br
        "Требуется перезапуск",          // ru_ru
        "Yeniden başlatma gerekli",      // tr_tr
        "Wymagane ponowne uruchomienie", // pl_pl
        "Restart required",              // en_us
    ];

    pub fn the_launcher_must_restart_before_the_new_storage_location_is_used() -> &'static str {
        pick(
            &TABLE_THE_LAUNCHER_MUST_RESTART_BEFORE_THE_NEW_STORAGE_LOCATION_IS_USED,
            active(),
        )
    }

    static TABLE_THE_LAUNCHER_MUST_RESTART_BEFORE_THE_NEW_STORAGE_LOCATION_IS_USED: [&str;
        Lang::COUNT] = [
        "必须重启启动器才能使用新的存储位置。",     // zh_cn
        "必須重新啟動啟動器才能使用新的儲存位置。", // zh_tw
        "新しい保存先を使用するには、ランチャーを再起動する必要があります。", // ja_jp
        "새 저장 위치를 사용하려면 런처를 다시 시작해야 합니다.", // ko_kr
        "Der Launcher muss neu gestartet werden, bevor der neue Speicherort verwendet wird.", // de_de
        "Le launcher doit redémarrer avant que le nouvel emplacement de stockage soit utilisé.", // fr_fr
        "El launcher debe reiniciarse antes de usar la nueva ubicación de almacenamiento.", // es_es
        "O launcher precisa ser reiniciado antes que o novo local de armazenamento seja usado.", // pt_br
        "Лаунчер необходимо перезапустить, чтобы использовать новое расположение.", // ru_ru
        "Yeni depolama konumunun kullanılması için başlatıcının yeniden başlatılması gerekir.", // tr_tr
        "Launcher musi zostać ponownie uruchomiony, zanim nowa lokalizacja magazynu zostanie użyta.", // pl_pl
        "The launcher must restart before the new storage location is used.", // en_us
    ];
}
