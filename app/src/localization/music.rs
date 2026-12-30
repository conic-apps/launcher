// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The music player

/// MusicPlayerOverlay strings.
pub mod music_player_overlay {
    use super::super::{Lang, active, pick};

    pub fn no_music() -> &'static str {
        pick(&TABLE_NO_MUSIC, active())
    }

    static TABLE_NO_MUSIC: [&str; Lang::COUNT] = [
        "暂无音乐",         // zh_cn
        "暫無音樂",         // zh_tw
        "音楽がありません", // ja_jp
        "음악 없음",        // ko_kr
        "Keine Musik",      // de_de
        "Aucune musique",   // fr_fr
        "Sin música",       // es_es
        "Nenhuma música",   // pt_br
        "Нет музыки",       // ru_ru
        "Müzik yok",        // tr_tr
        "Brak muzyki",      // pl_pl
        "No music",         // en_us
    ];

    pub fn empty_playlist() -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST, active())
    }

    static TABLE_EMPTY_PLAYLIST: [&str; Lang::COUNT] = [
        "播放列表为空",                        // zh_cn
        "播放清單為空",                        // zh_tw
        "プレイリストは空です",                // ja_jp
        "재생 목록이 비어 있습니다",           // ko_kr
        "Wiedergabeliste ist leer",            // de_de
        "La liste de lecture est vide",        // fr_fr
        "La lista de reproducción está vacía", // es_es
        "A playlist está vazia",               // pt_br
        "Плейлист пуст",                       // ru_ru
        "Çalma listesi boş",                   // tr_tr
        "Lista odtwarzania jest pusta",        // pl_pl
        "Playlist is empty",                   // en_us
    ];

    pub fn empty_playlist_hint() -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST_HINT, active())
    }

    static TABLE_EMPTY_PLAYLIST_HINT: [&str; Lang::COUNT] = [
        "将音频文件放入",                      // zh_cn
        "將音訊檔案放入",                      // zh_tw
        "",                                    // ja_jp
        "",                                    // ko_kr
        "Füge Audiodateien zum ",              // de_de
        "Ajoutez des fichiers audio dans le ", // fr_fr
        "Agrega archivos de audio a la ",      // es_es
        "Adicione arquivos de áudio à ",       // pt_br
        "Добавьте аудиофайлы в ",              // ru_ru
        "Çalmak için ",                        // tr_tr
        "Dodaj pliki audio do ",               // pl_pl
        "Add audio files to the ",             // en_us
    ];

    pub fn empty_playlist_hint_link() -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST_HINT_LINK, active())
    }

    static TABLE_EMPTY_PLAYLIST_HINT_LINK: [&str; Lang::COUNT] = [
        "音乐文件夹",         // zh_cn
        "音樂資料夾",         // zh_tw
        "音楽フォルダ",       // ja_jp
        "음악 폴더",          // ko_kr
        "Musikordner",        // de_de
        "dossier de musique", // fr_fr
        "carpeta de música",  // es_es
        "pasta de músicas",   // pt_br
        "папку с музыкой",    // ru_ru
        "müzik klasörüne",    // tr_tr
        "folderu z muzyką",   // pl_pl
        "music folder",       // en_us
    ];

    pub fn empty_playlist_hint_end() -> &'static str {
        pick(&TABLE_EMPTY_PLAYLIST_HINT_END, active())
    }

    static TABLE_EMPTY_PLAYLIST_HINT_END: [&str; Lang::COUNT] = [
        "即可开始播放",                           // zh_cn
        "即可開始播放",                           // zh_tw
        "にオーディオファイルを追加してください", // ja_jp
        "에 오디오 파일을 추가하세요",            // ko_kr
        " hinzu, um sie abzuspielen",             // de_de
        "",                                       // fr_fr
        "",                                       // es_es
        "",                                       // pt_br
        "",                                       // ru_ru
        " ses dosyaları ekleyin",                 // tr_tr
        "",                                       // pl_pl
        " to get started",                        // en_us
    ];
}
