mod artists;
pub mod downloads;
mod eq;
mod frame;
mod playlists;
mod profile;
mod songs;
pub mod soulseek;
mod tags;
pub mod updates;
pub mod youtube;
use crate::services::library::{AlbumRow, Browse, Category, GroupRow, QueueRow, home::Home};
use crate::services::library::{Folder, Library as LibraryService, Progress, Track, TrackDetail};
use crate::services::library::{artwork::Artwork, watch::LiveUpdates};
use crate::services::player::{Command, Context, Player, PlayerState, Sound};
use crate::services::queue::{Repeat, TrackRef};
type Library = std::sync::Arc<LibraryService>;
use crate::{error::CommandError, services::settings::Settings};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

fn dispatch(player: &Player, command: Command) -> Result<(), CommandError> {
    player
        .send(command)
        .then_some(())
        .ok_or(CommandError::PlayerUnavailable)
}

#[tauri::command]
fn play_track(player: State<'_, Player>, id: u32) -> Result<(), CommandError> {
    dispatch(&player, Command::Play(TrackRef::Local(id)))
}
#[tauri::command]
fn play_context(player: State<'_, Player>, context: Context) -> Result<(), CommandError> {
    dispatch(&player, Command::Context(context))
}
#[tauri::command]
fn next(player: State<'_, Player>) -> Result<(), CommandError> {
    dispatch(&player, Command::Next)
}
#[tauri::command]
fn prev(player: State<'_, Player>) -> Result<(), CommandError> {
    dispatch(&player, Command::Previous)
}
#[tauri::command]
fn set_shuffle(player: State<'_, Player>, enabled: bool) -> Result<(), CommandError> {
    dispatch(&player, Command::Shuffle(enabled))
}
#[tauri::command]
fn set_repeat(player: State<'_, Player>, mode: Repeat) -> Result<(), CommandError> {
    dispatch(&player, Command::Repeat(mode))
}
#[tauri::command]
fn queue_add(player: State<'_, Player>, ids: Vec<u32>, next: bool) -> Result<(), CommandError> {
    let tracks = ids.into_iter().map(TrackRef::Local).collect();
    dispatch(&player, Command::Add(tracks, next))
}
#[tauri::command]
fn queue_remove(player: State<'_, Player>, key: u32) -> Result<(), CommandError> {
    dispatch(&player, Command::Remove(key))
}
#[tauri::command]
fn queue_move(player: State<'_, Player>, key: u32, to: u32) -> Result<(), CommandError> {
    dispatch(&player, Command::Move(key, to as usize))
}
#[tauri::command]
fn queue_play(player: State<'_, Player>, key: u32) -> Result<(), CommandError> {
    dispatch(&player, Command::Select(key))
}
#[tauri::command]
async fn get_queue(
    player: State<'_, Player>,
    library: State<'_, Library>,
    offset: u32,
    limit: u32,
) -> Result<Vec<QueueRow>, CommandError> {
    Ok(library.queue_rows(&player.entries(offset, limit))?)
}
#[tauri::command]
fn pause(player: State<'_, Player>) -> Result<(), CommandError> {
    dispatch(&player, Command::Pause)
}
#[tauri::command]
fn resume(player: State<'_, Player>) -> Result<(), CommandError> {
    dispatch(&player, Command::Resume)
}
#[tauri::command]
fn stop(player: State<'_, Player>) -> Result<(), CommandError> {
    dispatch(&player, Command::Stop)
}
#[tauri::command]
fn seek(player: State<'_, Player>, position_ms: u32) -> Result<(), CommandError> {
    dispatch(&player, Command::Seek(position_ms))
}
#[tauri::command]
fn set_volume(player: State<'_, Player>, volume: u8) -> Result<(), CommandError> {
    if volume > 100 {
        return Err(CommandError::InvalidVolume);
    }
    dispatch(&player, Command::Volume(volume))
}
#[tauri::command]
fn player_snapshot(player: State<'_, Player>) -> PlayerState {
    player.snapshot()
}

#[tauri::command]
fn get_spectrum(player: State<'_, Player>) -> Sound {
    player.spectrum()
}

#[tauri::command]
async fn get_home(library: State<'_, Library>, day: u32, spin: u32) -> Result<Home, CommandError> {
    Ok(library.home(day, spin)?)
}

#[tauri::command]
async fn get_albums(
    library: State<'_, Library>,
    query: String,
) -> Result<Vec<AlbumRow>, CommandError> {
    Ok(library.albums(query)?)
}

#[tauri::command]
async fn output_devices() -> Result<Vec<String>, CommandError> {
    tauri::async_runtime::spawn_blocking(Player::devices)
        .await
        .map_err(|_| CommandError::PlayerUnavailable)
}

#[tauri::command]
async fn set_output_device(
    player: State<'_, Player>,
    settings: State<'_, Settings>,
    name: Option<String>,
) -> Result<(), CommandError> {
    settings.set("output_device", name.as_deref())?;
    dispatch(&player, Command::Device(name))
}

#[tauri::command]
fn tray_enabled(app: AppHandle) -> bool {
    app.tray_by_id("player").is_some()
}

#[tauri::command]
fn set_tray(
    app: AppHandle,
    settings: State<'_, Settings>,
    enabled: bool,
) -> Result<(), CommandError> {
    crate::desktop::tray(&app, enabled).map_err(|_| CommandError::StorageUnavailable)?;
    settings.set("tray", enabled.then_some("1"))?;
    Ok(())
}

#[tauri::command]
async fn export_log(app: AppHandle) -> Result<bool, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_file_name("soulgem.log")
            .add_filter("Log", &["log"])
            .blocking_save_file()
        else {
            return Ok(false);
        };
        let path = file.into_path().map_err(|_| CommandError::InvalidFile)?;
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("log"))
        {
            return Err(CommandError::InvalidFile);
        }
        let source = app
            .path()
            .app_log_dir()
            .map_err(|_| CommandError::StorageUnavailable)?
            .join("soulgem.log");
        let data = std::fs::read(source).map_err(|_| CommandError::StorageUnavailable)?;
        std::fs::write(path, data).map_err(|_| CommandError::StorageUnavailable)?;
        Ok(true)
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)?
}

#[tauri::command]
async fn add_folder(
    app: AppHandle,
    drop_id: Option<u32>,
) -> Result<Option<crate::services::library::FolderImport>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let paths = if let Some(id) = drop_id {
            app.state::<crate::desktop::FolderDrop>()
                .take(id)
                .ok_or(CommandError::InvalidFolder)?
        } else {
            let Some(folder) = app
                .dialog()
                .file()
                .set_title("Add music folder")
                .blocking_pick_folder()
            else {
                return Ok(None);
            };
            vec![
                folder
                    .into_path()
                    .map_err(|_| CommandError::InvalidFolder)?,
            ]
        };
        let result = app.state::<Library>().add_folders(&paths)?;
        if result.added > 0 {
            app.state::<LiveUpdates>().refresh();
        }
        Ok(Some(result))
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)?
}

#[tauri::command]
async fn remove_folder(
    app: AppHandle,
    library: State<'_, Library>,
    id: u32,
    subfolder: String,
) -> Result<(), CommandError> {
    library.stop_scanning(id, &subfolder)?;
    // Nothing new can turn up, so there is no need for a scan.
    app.state::<LiveUpdates>().renew();
    app.state::<Artwork>().clean();
    let _ = app.emit("library://changed", ());
    Ok(())
}

#[tauri::command]
async fn remove_missing(
    app: AppHandle,
    library: State<'_, Library>,
    ids: Vec<u32>,
) -> Result<(), CommandError> {
    library.remove_missing(&ids)?;
    let _ = app.emit("library://changed", ());
    Ok(())
}

#[tauri::command]
async fn get_folders(library: State<'_, Library>) -> Result<Vec<Folder>, CommandError> {
    Ok(library.folders()?)
}

#[tauri::command]
async fn get_album_cover(
    artwork: State<'_, Artwork>,
    name: String,
    full: bool,
) -> Result<Option<String>, CommandError> {
    Ok(artwork.album(name, full).await)
}

#[tauri::command]
async fn get_album_artists(
    library: State<'_, Library>,
    name: String,
) -> Result<Vec<String>, CommandError> {
    Ok(library.album_artists(&name)?)
}

#[tauri::command]
async fn get_cover(
    artwork: State<'_, Artwork>,
    id: u32,
    large: bool,
) -> Result<Option<String>, CommandError> {
    Ok(artwork.get(id, large).await)
}

/// The original picture instead of a thumbnail.
#[tauri::command]
async fn get_full_cover(
    artwork: State<'_, Artwork>,
    id: u32,
) -> Result<Option<String>, CommandError> {
    Ok(artwork.full(id).await)
}

pub fn publish_scan(app: &AppHandle, progress: &Progress) {
    let _ = app.emit("library://scan_progress", progress);
    if !progress.running {
        app.state::<Artwork>().clean();
        let _ = app.emit("library://changed", ());
    }
}

#[tauri::command]
async fn rescan(app: AppHandle) -> Result<Vec<u32>, CommandError> {
    Ok(tauri::async_runtime::spawn_blocking(move || {
        // A drive that was away at launch can be watched from now on.
        app.state::<LiveUpdates>().renew();
        app.state::<Library>().scan(|p| publish_scan(&app, p))
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)??)
}

#[tauri::command]
fn cancel_scan(library: State<'_, Library>) {
    library.cancel();
}

#[tauri::command]
fn scan_progress(library: State<'_, Library>) -> Result<Progress, CommandError> {
    Ok(library.progress()?)
}

#[tauri::command]
async fn get_track_ids(
    library: State<'_, Library>,
    view: Browse,
) -> Result<Vec<u32>, CommandError> {
    Ok(library
        .selection(&view)?
        .into_iter()
        .map(|TrackRef::Local(id)| id)
        .collect())
}

#[tauri::command]
async fn get_tracks(
    library: State<'_, Library>,
    view: Browse,
    offset: u32,
    limit: u32,
) -> Result<Vec<Track>, CommandError> {
    Ok(library.tracks(&view, offset, limit)?)
}

#[tauri::command]
async fn count_tracks(library: State<'_, Library>, view: Browse) -> Result<u32, CommandError> {
    Ok(library.count(&view)?)
}

#[tauri::command]
async fn get_groups(
    library: State<'_, Library>,
    kind: Category,
    query: String,
    descending: bool,
    offset: u32,
) -> Result<Vec<GroupRow>, CommandError> {
    Ok(library.groups(kind, query, descending, offset)?)
}

#[tauri::command]
async fn get_children(
    library: State<'_, Library>,
    folder: u32,
    path: String,
) -> Result<Vec<String>, CommandError> {
    Ok(library.children(folder, &path)?)
}

#[tauri::command]
async fn get_track_detail(
    library: State<'_, Library>,
    id: u32,
) -> Result<Option<TrackDetail>, CommandError> {
    Ok(library.detail(id)?)
}

#[tauri::command]
fn get_startup_volume(settings: State<'_, Settings>) -> Result<u8, CommandError> {
    Ok(settings.startup_volume()?)
}

#[tauri::command]
fn save_startup_volume(settings: State<'_, Settings>, volume: u8) -> Result<u8, CommandError> {
    Ok(settings.save_startup_volume(volume)?)
}

pub fn builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::new().commands(tauri_specta::collect_commands![
        eq::set_eq_enabled,
        eq::set_eq_settings,
        eq::list_eq_profiles,
        eq::save_eq_profile,
        eq::load_eq_profile,
        eq::rename_eq_profile,
        eq::delete_eq_profile,
        profile::get_profile,
        profile::save_profile,
        profile::pick_profile_picture,
        profile::forget_profile_picture,
        profile::get_recent_pictures,
        profile::use_recent_picture,
        profile::forget_recent_picture,
        profile::get_stats,
        profile::get_badges,
        profile::get_recap,
        downloads::get_download_folder,
        downloads::pick_download_folder,
        soulseek::get_soulseek,
        soulseek::soulseek_open,
        soulseek::soulseek_sign_in,
        soulseek::soulseek_sign_out,
        soulseek::soulseek_at_start,
        soulseek::soulseek_search,
        soulseek::soulseek_stop_search,
        soulseek::soulseek_results,
        soulseek::soulseek_whole_folder,
        soulseek::soulseek_download,
        soulseek::soulseek_cancel,
        soulseek::soulseek_retry,
        soulseek::soulseek_clear_finished,
        soulseek::soulseek_share_folder,
        soulseek::soulseek_unshare_folder,
        updates::get_updates,
        updates::update_arrived,
        updates::set_update_way,
        updates::look_for_update,
        updates::fetch_update,
        updates::stop_update,
        updates::restart_to_update,
        updates::open_update_page,
        youtube::youtube_state,
        youtube::youtube_check,
        youtube::youtube_set_up,
        youtube::youtube_stop_setup,
        youtube::youtube_find,
        youtube::youtube_picture,
        youtube::youtube_download,
        youtube::youtube_retry,
        youtube::youtube_remove,
        youtube::youtube_clear,
        youtube::youtube_open,
        frame::get_frame,
        frame::set_frame,
        frame::pin_window,
        frame::drag_window,
        get_startup_volume,
        output_devices,
        set_output_device,
        tray_enabled,
        set_tray,
        export_log,
        save_startup_volume,
        add_folder,
        remove_folder,
        remove_missing,
        get_folders,
        rescan,
        get_cover,
        get_full_cover,
        get_album_cover,
        cancel_scan,
        scan_progress,
        get_tracks,
        get_track_ids,
        tags::get_tags,
        tags::edit_tags,
        tags::save_tag,
        tags::merge_tags,
        tags::delete_tag,
        playlists::get_playlists,
        playlists::import_playlist,
        playlists::musicbee_playlists,
        playlists::import_playlists,
        playlists::export_playlist,
        playlists::playlist_entries,
        playlists::create_playlist,
        playlists::rename_playlist,
        playlists::delete_playlist,
        playlists::add_tracks_to_playlist,
        playlists::remove_entries,
        playlists::reorder_playlist,
        playlists::relink_track,
        get_groups,
        get_albums,
        get_home,
        get_spectrum,
        get_album_artists,
        get_children,
        artists::get_artist,
        artists::look_up_artist,
        artists::pick_portrait,
        artists::forget_portrait,
        artists::get_mix,
        count_tracks,
        get_track_detail,
        songs::get_details,
        songs::edit_songs,
        songs::pick_cover,
        songs::fetch_cover,
        songs::find_releases,
        songs::match_release,
        songs::find_songs,
        songs::get_lyrics,
        songs::search_lyrics,
        songs::choose_lyrics,
        songs::embed_lyrics,
        songs::search_web,
        play_track,
        play_context,
        next,
        prev,
        set_shuffle,
        set_repeat,
        queue_add,
        queue_remove,
        queue_move,
        queue_play,
        get_queue,
        pause,
        resume,
        stop,
        seek,
        set_volume,
        player_snapshot
    ])
}
