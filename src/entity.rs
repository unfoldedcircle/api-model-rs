// Copyright (c) 2022 Unfolded Circle ApS and contributors
// SPDX-License-Identifier: Apache-2.0

//! Common entity-related data structures used in the Core & Integration APIs.
//!
//! See [Remote Two/3 API documentation](https://github.com/unfoldedcircle/core-api/tree/main/doc)
//! for more information, especially the [entity documentation](https://github.com/unfoldedcircle/core-api/tree/main/doc/entities).
//!
//! All variants will be serialized in `snake_case`.

use crate::{
    REGEX_HTTP_HEADER_NAME, REGEX_ID_CHARS, REGEX_LANGUAGE_CODE, REGEX_WEBVIEW_BACKGROUND_COLOR,
    REGEX_WEBVIEW_CERTIFICATE_SHA256,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_with::skip_serializing_none;
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;
use strum_macros::*;
use validator::{Validate, ValidationError, ValidationErrors};

pub const DEF_VOICE_SAMPLE_RATE: u32 = 16000;

/// Maximum length of a media identifier in characters.
///
/// Media identifiers are defined by the integration and may contain a path or a URL with metadata. For example, HEOS
/// identifiers in Home Assistant include the title, artist, album and artwork URL.
pub const MEDIA_ID_MAX_LENGTH: u64 = 2048;

/// Supported entity types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
#[cfg_attr(feature = "sqlx", derive(sqlx::Type))]
#[cfg_attr(feature = "sqlx", sqlx(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum EntityType {
    Button,
    Switch,
    Climate,
    Cover,
    Light,
    MediaPlayer,
    Sensor,
    /// Internal entity only at the moment
    Activity,
    /// Internal entity only at the moment
    Macro,
    Remote,
    IrEmitter,
    Select,
    Number,
    VoiceAssistant,
    /// Web view entity. Its commands are executed by the user interface of the Remote.
    Webview,
    /// Video stream entity. Its commands are executed by the user interface of the Remote.
    VideoStream,
}

/// Button features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum ButtonFeature {
    Press,
}

/// Button entity commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum ButtonCommand {
    Push,
}

/// Button entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum ButtonAttribute {
    State,
}

/// Switch features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SwitchFeature {
    OnOff,
    Toggle,
}

/// Switch entity commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SwitchCommand {
    On,
    Off,
    Toggle,
}

/// Switch entity device classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SwitchDeviceClass {
    /// The switch represents a switchable power outlet.
    Outlet,
    /// Generic switch.
    Switch,
}

/// Switch entity option fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SwitchOptionField {
    Readable,
}

/// Switch entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SwitchAttribute {
    State,
}

/// Climate entity features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum ClimateFeature {
    OnOff,
    Heat,
    Cool,
    CurrentTemperature,
    TargetTemperature,
    //TargetTemperatureRange Not yet implemented
    //Fan Not yet implemented
}

/// Climate entity option fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum ClimateOptionField {
    /// The unit of temperature measurement: `CELSIUS`, `FAHRENHEIT`.
    /// If not specified, the remote settings are used.
    TemperatureUnit,
    /// Step value for the UI for setting the target temperature.
    /// Defaults: `CELSIUS` = `0.5`, `FAHRENHEIT` = `1`. Smallest step size: `0.1`
    TargetTemperatureStep,
    /// Maximum temperature to show in the UI for the target temperature range.
    MaxTemperature,
    /// Minimum temperature to show in the UI for the target temperature range.
    MinTemperature,
    //FanModes Not yet implemented
}

/// Climate entity commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum ClimateCommand {
    On,
    Off,
    HvacMode,
    TargetTemperature,
    // TargetTemperatureRange,
    // FanMode,
}

/// Climate entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum ClimateAttribute {
    State,
    CurrentTemperature,
    TargetTemperature,
    TargetTemperatureHigh,
    TargetTemperatureLow,
    FanMode,
}

/// Cover entity features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum CoverFeature {
    Open,
    Close,
    Stop,
    Position,
    // Tilt,
    // TiltStop,
    // TiltPosition,
}

/// Cover entity commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum CoverCommand {
    Open,
    Close,
    Stop,
    Position,
}

/// Cover entity device classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum CoverDeviceClass {
    /// Window blinds or shutters which can be opened, closed or tilted.
    Blind,
    /// Window curtain or drapes which can be opened or closed.
    Curtain,
    /// Controllable garage door.
    Garage,
    /// Sun shades which can be opened to protect an area from the sun.
    Shade,
    /// Controllable door which can be opened and closed.
    Door,
    /// Controllable gate which can be opened and closed.
    Gate,
    /// A window which can be opened, closed, or tilted.
    Window,
}

/// Cover entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum CoverAttribute {
    State,
    Position,
    TiltPosition,
}

/// Light entity features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum LightFeature {
    OnOff,
    Toggle,
    Dim,
    Color,
    ColorTemperature,
}

/// Light entity commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum LightCommand {
    On,
    Off,
    Toggle,
}

/// Light entity option fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum LightOptionField {
    ColorTemperatureSteps,
}

/// Light entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum LightAttribute {
    State,
    Hue,
    Saturation,
    Brightness,
    ColorTemperature,
}

/// Media player entity features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum MediaPlayerFeature {
    /// The media player can be switched on and off.
    OnOff,
    /// The media player's power state can be toggled.
    Toggle,
    /// The volume level can be set to a specific level.
    Volume,
    /// The volume can be adjusted up (louder) and down.
    VolumeUpDown,
    /// The mute state can be toggled.
    MuteToggle,
    /// The volume can be muted.
    Mute,
    /// The volume can be un-muted.
    Unmute,
    /// The player supports starting and pausing media playback.
    PlayPause,
    /// The player supports stopping media playback.
    Stop,
    /// The player supports skipping to the next track.
    Next,
    /// The player supports returning to the previous track.
    Previous,
    /// The player supports fast-forwarding the current track.
    FastForward,
    /// The player supports rewinding the current track.
    Rewind,
    /// The current track or playlist can be repeated.
    Repeat,
    /// The player supports random playback / shuffling the current playlist.
    Shuffle,
    /// The player supports seeking the playback position.
    Seek,
    /// The player announces the duration of the current media being played.
    MediaDuration,
    /// The player announces the current position of the media being played.
    MediaPosition,
    /// The player announces the media title.
    MediaTitle,
    /// The player announces the media artist.
    MediaArtist,
    /// The player announces the media album if music is being played.
    MediaAlbum,
    /// The player provides an image url of the media being played.
    MediaImageUrl,
    /// The player announces the content type of media being played.
    MediaType,
    /// Directional pad navigation provides cursor_up, _down, _left, _right, _enter commands.
    #[serde(rename = "dpad")]
    #[strum(serialize = "dpad")]
    DPad,
    /// Number pad, provides digit_0 .. digit_9 commands.
    Numpad,
    /// Home navigation support with home and back commands.
    Home,
    /// Menu navigation support with menu and back commands.
    Menu,
    /// Context menu (for example, right-clicking or long pressing an item).
    ContextMenu,
    /// Program guide support with guide and back commands.
    Guide,
    /// Information popup / menu support with info and back commands.
    Info,
    /// Color button support for function_red, _green, _yellow, _blue commands.
    ColorButtons,
    /// Channel zapping support with channel_up and _down commands.
    ChannelSwitcher,
    /// Media playback sources or inputs can be selected.
    SelectSource,
    /// Sound modes can be selected, e.g., stereo or surround.
    SelectSoundMode,
    /// The media can be ejected, e.g., a slot-in CD or USB stick.
    Eject,
    /// The player supports opening and closing, e.g., a disc tray.
    OpenClose,
    /// The player supports selecting or switching the audio track.
    AudioTrack,
    /// The player supports selecting or switching subtitles.
    Subtitle,
    /// The player has recording capabilities with record, my_recordings, live commands.
    Record,
    /// The player supports a settings menu.
    Settings,
    /// Press-and-hold mode: commands with the `press` parameter while a button is held, ended by
    /// the `stop_send` command.
    PressAndHold,
    /// The player supports playing a specific media item.
    PlayMedia,
    /// The player supports the play_media action parameter to either play or enqueue.
    PlayMediaAction,
    /// The player allows clearing the active playlist.
    ClearPlaylist,
    /// The player supports browsing media containers.
    BrowseMedia,
    /// The player supports searching for media items.
    SearchMedia,
    /// The player provides a list of media classes as filter for searches.
    SearchMediaClasses,
    /// The player can be grouped with other players for synchronous playback.
    Grouping,
    /// The volume of the whole group can be set and changed in steps.
    GroupVolume,
    /// The whole group can be muted and un-muted.
    GroupMute,
    /// The playback of another player can be moved to this player.
    TransferPlayback,
}

/// Media player entity commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
#[allow(non_camel_case_types)]
pub enum MediaPlayerCommand {
    /// Switch on media player.
    On,
    /// Switch off media player.
    Off,
    /// Toggle the current power state.
    Toggle,
    /// Toggle play / pause.
    PlayPause,
    /// Stop playback.
    Stop,
    /// Go back to previous track.
    Previous,
    /// Skip to next track.
    Next,
    /// Fast forward current track.
    FastForward,
    /// Rewind current track.
    Rewind,
    /// Seek to given position in current track.
    Seek,
    /// Set volume to given level.
    Volume,
    /// Increase volume.
    VolumeUp,
    /// Decrease volume.
    VolumeDown,
    /// Toggle mute state.
    MuteToggle,
    /// Mute volume.
    Mute,
    /// Unmute volume.
    Unmute,
    /// Repeat track or playlist.
    Repeat,
    /// Shuffle playlist or start random playback.
    Shuffle,
    /// Channel up.
    ChannelUp,
    /// Channel down.
    ChannelDown,
    /// Directional pad up
    CursorUp,
    /// Directional pad down
    CursorDown,
    /// Directional pad left
    CursorLeft,
    /// Directional pad right
    CursorRight,
    /// Directional pad enter
    CursorEnter,
    /// Number pad digit 0
    Digit_0,
    /// Number pad digit 1
    Digit_1,
    /// Number pad digit 2
    Digit_2,
    /// Number pad digit 3
    Digit_3,
    /// Number pad digit 4
    Digit_4,
    /// Number pad digit 5
    Digit_5,
    /// Number pad digit 6
    Digit_6,
    /// Number pad digit 7
    Digit_7,
    /// Number pad digit 8
    Digit_8,
    /// Number pad digit 9
    Digit_9,
    /// Function red
    FunctionRed,
    /// Function green
    FunctionGreen,
    /// Function yellow
    FunctionYellow,
    /// Function blue
    FunctionBlue,
    /// Home menu
    Home,
    /// General menu
    Menu,
    /// Context menu
    ContextMenu,
    /// Program guide menu.
    Guide,
    /// Information menu / what's playing.
    Info,
    /// Back / exit function for menu navigation.
    Back,
    /// Select media playback source or input from the available sources.
    SelectSource,
    /// Select a sound mode from the available modes.
    SelectSoundMode,
    /// Start, stop, or open recording menu (device dependant).
    Record,
    /// Open recordings.
    MyRecordings,
    /// Switch to live view.
    Live,
    /// Eject media.
    Eject,
    /// Open or close.
    OpenClose,
    /// Switch or select audio track.
    AudioTrack,
    /// Switch or select subtitle.
    Subtitle,
    /// Settings menu
    Settings,
    /// Play or enqueue a media item.
    PlayMedia,
    /// Remove all items from the playback queue. Current playback behavior is integration-dependent (keep playing the current item or clearing everything).
    ClearPlaylist,
    /// Add the players in the `group_members` parameter to the group of this player.
    Join,
    /// Remove this player from its group, or the players in the optional `group_members` parameter from the group of this player.
    Unjoin,
    /// Set the group to this player and the players in the `group_members` parameter. With an empty list, this player plays alone.
    SetGroup,
    /// Set the volume of the whole group to the `volume` parameter: 0..100.
    GroupVolume,
    /// Increase the volume of the whole group.
    GroupVolumeUp,
    /// Decrease the volume of the whole group.
    GroupVolumeDown,
    /// Mute all players of the group.
    GroupMute,
    /// Un-mute all players of the group.
    GroupUnmute,
    /// Toggle the mute state of the whole group.
    GroupMuteToggle,
    /// Move the playback of the player in the optional `source` parameter to this player.
    TransferPlayback,
    /// Stop an active press-and-hold command. Requires the `press_and_hold` feature.
    StopSend,
}

/// Media player entity device classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum MediaPlayerDeviceClass {
    /// Audio-video receiver.
    Receiver,
    /// Set-top box for multichannel video and media playback.
    SetTopBox,
    /// Smart speakers or stereo device.
    Speaker,
    /// Device for media streaming services.
    StreamingBox,
    /// Television device.
    TV,
}

/// Media player entity option fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum MediaPlayerOptionField {
    /// Additional commands the media-player supports, which are not covered in the feature list.
    SimpleCommands,
    /// Number of available volume steps for the set volume command and UI controls.
    VolumeSteps,
    /// Bit-field indicating if the `browse` and `search` commands support stable media IDs:
    ///
    /// - Bit 0: `browse` always returns stable ids.
    /// - Bit 1: `browse` supports stable ids with the `stable_ids` parameter.
    /// - Bit 2: `search` always returns stable ids.
    /// - Bit 3: `search` returns stable ids with the `stable_ids` parameter.
    ///
    /// Default if not provided: `browse` and `search` always return stable IDs (Bit 0 | Bit 2)
    StableIdSupport,
}

/// Media player media content types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaContentType {
    Album,
    App,
    Apps,
    Artist,
    Channel,
    Channels,
    Composer,
    Episode,
    Game,
    Genre,
    Image,
    Movie,
    Music,
    Playlist,
    Podcast,
    Radio,
    Season,
    Track,
    TvShow,
    Url,
    Video,
    // Custom content type of the integration driver
    Other(String),
}

impl MediaContentType {
    pub fn as_str(&self) -> &str {
        self.as_ref()
    }
}

impl AsRef<str> for MediaContentType {
    fn as_ref(&self) -> &str {
        match self {
            MediaContentType::Album => "album",
            MediaContentType::App => "app",
            MediaContentType::Apps => "apps",
            MediaContentType::Artist => "artist",
            MediaContentType::Channel => "channel",
            MediaContentType::Channels => "channels",
            MediaContentType::Composer => "composer",
            MediaContentType::Episode => "episode",
            MediaContentType::Game => "game",
            MediaContentType::Genre => "genre",
            MediaContentType::Image => "image",
            MediaContentType::Movie => "movie",
            MediaContentType::Music => "music",
            MediaContentType::Playlist => "playlist",
            MediaContentType::Podcast => "podcast",
            MediaContentType::Radio => "radio",
            MediaContentType::Season => "season",
            MediaContentType::Track => "track",
            MediaContentType::TvShow => "tv_show",
            MediaContentType::Url => "url",
            MediaContentType::Video => "video",
            MediaContentType::Other(s) => s.as_str(),
        }
    }
}

impl From<&str> for MediaContentType {
    fn from(s: &str) -> Self {
        match s {
            "album" => MediaContentType::Album,
            "app" => MediaContentType::App,
            "apps" => MediaContentType::Apps,
            "artist" => MediaContentType::Artist,
            "channel" => MediaContentType::Channel,
            "channels" => MediaContentType::Channels,
            "composer" => MediaContentType::Composer,
            "episode" => MediaContentType::Episode,
            "game" => MediaContentType::Game,
            "genre" => MediaContentType::Genre,
            "image" => MediaContentType::Image,
            "movie" => MediaContentType::Movie,
            "music" => MediaContentType::Music,
            "playlist" => MediaContentType::Playlist,
            "podcast" => MediaContentType::Podcast,
            "radio" => MediaContentType::Radio,
            "season" => MediaContentType::Season,
            "track" => MediaContentType::Track,
            "tv_show" => MediaContentType::TvShow,
            "url" => MediaContentType::Url,
            "video" => MediaContentType::Video,
            other => MediaContentType::Other(other.to_owned()),
        }
    }
}

impl Serialize for MediaContentType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MediaContentType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(MediaContentType::from(&s[..]))
    }
}

/// Media item classes.
#[derive(Debug, Clone, PartialEq, Eq, Display, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum MediaClass {
    Album,
    App,
    Artist,
    Channel,
    Composer,
    Directory,
    Episode,
    Game,
    Genre,
    Image,
    Movie,
    Music,
    Playlist,
    Podcast,
    Radio,
    Season,
    Track,
    TvShow,
    Url,
    Video,
    // Custom media class of the integration driver
    Other(String),
}

impl MediaClass {
    pub fn as_str(&self) -> &str {
        self.as_ref()
    }
}

impl AsRef<str> for MediaClass {
    fn as_ref(&self) -> &str {
        match self {
            MediaClass::Album => "album",
            MediaClass::App => "app",
            MediaClass::Artist => "artist",
            MediaClass::Channel => "channel",
            MediaClass::Composer => "composer",
            MediaClass::Directory => "directory",
            MediaClass::Episode => "episode",
            MediaClass::Game => "game",
            MediaClass::Genre => "genre",
            MediaClass::Image => "image",
            MediaClass::Movie => "movie",
            MediaClass::Music => "music",
            MediaClass::Playlist => "playlist",
            MediaClass::Podcast => "podcast",
            MediaClass::Radio => "radio",
            MediaClass::Season => "season",
            MediaClass::Track => "track",
            MediaClass::TvShow => "tv_show",
            MediaClass::Url => "url",
            MediaClass::Video => "video",
            MediaClass::Other(s) => s.as_str(),
        }
    }
}

impl From<&str> for MediaClass {
    fn from(s: &str) -> Self {
        match s {
            "album" => MediaClass::Album,
            "app" => MediaClass::App,
            "artist" => MediaClass::Artist,
            "channel" => MediaClass::Channel,
            "composer" => MediaClass::Composer,
            "directory" => MediaClass::Directory,
            "episode" => MediaClass::Episode,
            "game" => MediaClass::Game,
            "genre" => MediaClass::Genre,
            "image" => MediaClass::Image,
            "movie" => MediaClass::Movie,
            "music" => MediaClass::Music,
            "playlist" => MediaClass::Playlist,
            "podcast" => MediaClass::Podcast,
            "radio" => MediaClass::Radio,
            "season" => MediaClass::Season,
            "track" => MediaClass::Track,
            "tv_show" => MediaClass::TvShow,
            "url" => MediaClass::Url,
            "video" => MediaClass::Video,
            other => MediaClass::Other(other.to_owned()),
        }
    }
}

impl Serialize for MediaClass {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MediaClass {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(MediaClass::from(&s[..]))
    }
}

/// A player in the `group_members`, `group_candidates` and `transfer_sources` media-player attributes.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Validate)]
pub struct GroupMember {
    /// Entity identifier of the player.
    #[validate(length(min = 1, max = 255, message = "Invalid length (1..255)"))]
    pub entity_id: String,
    /// Fallback display name. Only shown if the entity is not configured on the Remote.
    #[validate(length(min = 1, max = 64, message = "Invalid length (1..64)"))]
    pub name: Option<String>,
    /// The player is a member which cannot be removed from the group.
    pub fixed: Option<bool>,
}

/// A media item which can be browsed or played.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Validate)]
pub struct BrowseMediaItem {
    /// Unique identifier of the item. May only be empty for special items like `root` or non-playable directories.
    #[validate(length(max = MEDIA_ID_MAX_LENGTH, message = "Invalid length (max = 2048)"))]
    pub media_id: String,
    /// Display name.
    #[validate(length(min = 1, max = 255, message = "Invalid length (1..255)"))]
    pub title: String,
    /// Optional subtitle
    #[validate(length(min = 1, max = 255, message = "Invalid length (1..255)"))]
    pub subtitle: Option<String>,
    /// Artist name.
    #[validate(length(min = 1, max = 255, message = "Invalid length (1..255)"))]
    pub artist: Option<String>,
    /// Album name.
    #[validate(length(min = 1, max = 255, message = "Invalid length (1..255)"))]
    pub album: Option<String>,
    /// Media class for further browse, search, or playback actions.
    pub media_class: Option<MediaClass>,
    /// Media content type for further browse, search, or playback actions.
    pub media_type: Option<MediaContentType>,
    /// If `true`, the item can be browsed (is a container) by using `media_id` and `media_type`.
    pub can_browse: Option<bool>,
    /// If `true`, the item can be played directly by using `media_id` and `media_type`.
    pub can_play: Option<bool>,
    /// If `true`, a search can be performed on the item by using `media_id` and `media_type`.
    pub can_search: Option<bool>,
    /// URL to download the media artwork, or a base64 encoded PNG or JPG image.
    ///
    /// The preferred size is 480x480 pixels.
    /// Use the following URI prefix to use a provided icon: `icon://uc:`, for example, `icon://uc:music`.
    /// Please use a URL whenever possible. Encoded images should be as small as possible.
    #[validate(length(min = 1, max = 32768, message = "Invalid length (1..32768)"))]
    pub thumbnail: Option<String>,
    /// Duration in seconds.
    pub duration: Option<u32>,
    /// Child items if this item is a container.
    /// Child items may not contain further child items (only one level of nesting is supported).
    /// A new browse request must be sent for deeper levels.
    #[validate(nested)]
    pub items: Option<Vec<BrowseMediaItem>>,
}

/// A media item returned as a search result.
///
/// Currently identical in shape to [BrowseMediaItem].
/// Defined as type to allow search-specific fields (e.g. relevance score) to be added
/// in the future without a major breaking change.
pub type SearchMediaItem = BrowseMediaItem;

/// Media play actions.
#[derive(Debug, Clone, PartialEq, Eq, Display, VariantNames, Default)] // strum_macros
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum MediaPlayAction {
    #[default]
    PlayNow,
    PlayNext,
    AddToQueue,
    Other(String),
}

impl MediaPlayAction {
    pub fn as_str(&self) -> &str {
        self.as_ref()
    }
}

impl AsRef<str> for MediaPlayAction {
    fn as_ref(&self) -> &str {
        match self {
            MediaPlayAction::PlayNow => "PLAY_NOW",
            MediaPlayAction::PlayNext => "PLAY_NEXT",
            MediaPlayAction::AddToQueue => "ADD_TO_QUEUE",
            MediaPlayAction::Other(s) => s.as_str(),
        }
    }
}

impl From<&str> for MediaPlayAction {
    fn from(s: &str) -> Self {
        match s {
            "PLAY_NOW" => MediaPlayAction::PlayNow,
            "PLAY_NEXT" => MediaPlayAction::PlayNext,
            "ADD_TO_QUEUE" => MediaPlayAction::AddToQueue,
            other => MediaPlayAction::Other(other.to_owned()),
        }
    }
}

impl Serialize for MediaPlayAction {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MediaPlayAction {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(MediaPlayAction::from(&s[..]))
    }
}

/// Media player repeat modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum MediaPlayerRepeatMode {
    Off,
    All,
    One,
}

/// Media player entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum MediaPlayerAttribute {
    /// State of the media player, influenced by the play and power commands.
    State,
    /// Current volume level.
    Volume,
    /// Flag if the volume is muted.
    Muted,
    /// Current media position in seconds.
    MediaPosition,
    /// Optional timestamp when `media_position` was last updated. Requires integration support.
    MediaPositionUpdatedAt,
    /// Media duration in seconds.
    MediaDuration,
    /// Currently playing media information.
    MediaTitle,
    /// Currently playing media information.
    MediaArtist,
    /// Currently playing media information.
    MediaAlbum,
    /// The content ID of media being played.
    MediaId,
    /// The content type of media being played.
    MediaType,
    /// URL to retrieve the album art or an image representing what's being played.
    MediaImageUrl,
    MediaImageUrlSmall,
    MediaImageUrlMedium,
    MediaImageUrlLarge,
    /// Title of Playlist currently playing.
    MediaPlaylist,
    /// Current repeat mode.
    Repeat,
    /// Shuffle mode on or off.
    Shuffle,
    /// Currently selected media or input source.
    Source,
    /// Available media or input sources.
    SourceList,
    /// Currently selected sound mode.
    SoundMode,
    /// Available sound modes.
    SoundModeList,
    /// List of media classes to use as a filter for `search_media`. Custom classes should be avoided.
    SearchMediaClasses,
    /// List of supported [MediaPlayAction].
    PlayMediaAction,
    /// List of [GroupMember]: the players grouped with this one for synchronous playback, including this player.
    /// The group leader is the first item, if there is one. Empty if the player is not grouped.
    /// A player which is a permanent group lists its speakers and not itself.
    GroupMembers,
    /// List of [GroupMember]: the players which can be added to the group of this player.
    GroupCandidates,
    /// Volume of the whole group: 0..100.
    GroupVolume,
    /// All players of the group which can be muted are muted.
    GroupMuted,
    /// List of [GroupMember]: the players whose playback can be moved to this player.
    TransferSources,
}

/// Sensor entity option fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SensorOptionField {
    /// Label for a custom sensor if `device_class` is not specified or to override a default unit.
    CustomLabel,
    /// Unit label for a custom sensor if `device_class` is not specified or to override a default
    /// unit.
    CustomUnit,
    /// The sensor's native unit of measurement to perform automatic conversion. Applicable to
    /// device classes: `temperature`.
    NativeUnit,
    /// Number of decimal places to show in the UI if the sensor provides the measurement as a
    /// number. Not applicable to string values and the `timestamp` and `date` device classes.
    /// A `duration` value is rounded to this number of decimal places before it is formatted as
    /// a time span.
    Decimals,
}

/// Sensor entity device classes.
///
/// The `timestamp`, `date` and `duration` device classes are formatted by the UI as a date, time
/// or time span, with the localization settings of the Remote. The value must be sent in the
/// specified machine-readable format and must not be formatted for display.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SensorDeviceClass {
    /// Generic sensor with custom label and unit
    Custom,
    /// Battery charge in %
    Battery,
    /// Electrical current in ampere
    Current,
    /// Calendar date without a time. Value: text in ISO 8601 format `YYYY-MM-DD`, e.g.
    /// `2026-11-15`.
    Date,
    /// Time span, default unit: s. Supported units: `ms`, `s`, `min`, `h`, `d`. Value: number in
    /// the unit of the sensor.
    ///
    /// A value in `min`, `h` or `d` is shown as a time span in the unit of the sensor and the next
    /// smaller unit, e.g. `1.5` hours as `1h 30m`. A value in `ms` or `s` is shown as a number
    /// with the unit.
    Duration,
    /// Energy in kilowatt-hour
    Energy,
    /// Humidity in %
    Humidity,
    /// Power in watt or kilowatt
    Power,
    /// Temperature with automatic °C, °F conversion, depending on remote settings.
    /// Use native_unit option if the temperature is measured in °F.
    Temperature,
    /// Point in time. Value: text in RFC 3339 format, including the UTC offset, e.g.
    /// `2026-11-15T04:23:31+00:00`.
    Timestamp,
    /// Voltage in volt
    Voltage,
    /// Binary sensor. The specific binary device class is stored in the `unit` attribute.
    Binary,
}

/// Sensor entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SensorAttribute {
    State,
    Value,
    Unit,
}

/// Activity features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum ActivityFeature {
    OnOff,
    Start,
    Stop,
}

/// Activity entity commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum ActivityCommand {
    On,
    /// Turn off an activity by running the off-sequence
    Off,
    /// Start an activity by running the on-sequence
    Start,
    /// Abort a running on- or off-sequence
    Stop,
}

/// Macro features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum MacroFeature {
    Run,
    Stop,
}

/// Macro entity commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum MacroCommand {
    /// Run a macro
    Run,
    /// Abort a running macro
    Stop,
}

/// Remote entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum RemoteAttribute {
    State,
}

/// IR-emitter entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum IrEmitterAttribute {
    State,
}

/// Voice Assistant features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VoiceAssistantFeature {
    /// Voice command is transcribed and sent back to the Remote in the AssistantEvent::SttResponse event.
    Transcription,
    /// Textual response about the performed action with the AssistantEvent::TextResponse event.
    ResponseText,
    /// Speech response about the performed action with the AssistantEvent::SpeechResponse event.
    ResponseSpeech,
}

/// Voice Assistant entity option fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VoiceAssistantOptionField {
    AudioCfg,
    Profiles,
    PreferredProfile,
}

/// Voice Assistant entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VoiceAssistantAttribute {
    State,
}

/// Voice Assistant entity options.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, Serialize, Deserialize, Validate)]
pub struct VoiceAssistantEntityOptions {
    #[validate(nested)]
    pub audio_cfg: Option<AudioConfiguration>,
    #[validate(nested)]
    pub profiles: Option<Vec<VoiceAssistantProfile>>,
    #[validate(length(max = 36, message = "Invalid length (max = 36)"))]
    pub preferred_profile: Option<String>,
}

/// Voice Assistant profile.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Validate)]
pub struct VoiceAssistantProfile {
    /// Profile identifier.
    #[validate(length(max = 36, message = "Invalid length (max = 36)"))]
    #[validate(regex(path = "*REGEX_ID_CHARS"))]
    pub id: String,
    /// Friendly name to show in UI.
    #[validate(length(min = 1, max = 50, message = "Invalid length (max = 50)"))]
    pub name: String,
    /// Optional language code if the profile represents a specific language for speech recognition.
    #[validate(regex(path = "*REGEX_LANGUAGE_CODE"))]
    pub language: Option<String>,
    /// Supported features of this profile if different from the entity features.
    /// This overwrites the entity features. An empty array means "no features".
    pub features: Option<Vec<VoiceAssistantFeature>>,
}

/// Audio stream specification.
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct AudioConfiguration {
    /// Number of audio channels. Default: 1
    #[validate(range(min = 1, max = 2))]
    #[serde(default = "default_audio_channels")]
    pub channels: u8,
    /// Audio sample rate in Hz.
    /// This should be one of the commonly used sample rates: 8000, 11025, 16000, 22050, 24000, 44100
    /// Other sample rates might not be supported.
    #[validate(range(min = 8000, max = 48000))]
    #[serde(default = "default_audio_sample_rate")]
    pub sample_rate: u32,
    /// Audio sample format.
    #[serde(default)]
    pub sample_format: SampleFormat,
}

fn default_audio_channels() -> u8 {
    1
}

fn default_audio_sample_rate() -> u32 {
    DEF_VOICE_SAMPLE_RATE
}

impl Default for AudioConfiguration {
    fn default() -> Self {
        Self {
            channels: default_audio_channels(),
            sample_rate: default_audio_sample_rate(),
            sample_format: SampleFormat::default(),
        }
    }
}

/// Audio format specification
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SampleFormat {
    #[default]
    /// Signed 16 bit
    I16,
    /// Signed 32 bit
    I32,
    /// Unsigned 16 bit
    U16,
    /// Unsigned 32 bit
    U32,
    /// Float 32 bit
    F32,
}

/// Select entity features. This entity has no features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SelectFeature {}

/// Select entity commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SelectCommand {
    SelectOption,
    SelectFirst,
    SelectLast,
    SelectNext,
    SelectPrevious,
}

/// Select entity option fields. This entity has no options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SelectOptionField {}

/// Select entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum SelectAttribute {
    State,
    CurrentOption,
    Options,
}

/// Number entity features. The `value` feature is always present, even if not specified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum NumberFeature {
    Value,
    /// The device supports a transition time to reach a new value: `duration` parameter of the
    /// `set_value` command. Optional, only set if supported by the device.
    Transition,
}

/// Number entity commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum NumberCommand {
    /// Set the value. Parameters: `value`, optional `duration` in milliseconds, which requires the
    /// `transition` feature.
    SetValue,
    /// Increase the value by `step` (defaults to the `step` option), clamped at `max`.
    Increment,
    /// Decrease the value by `step` (defaults to the `step` option), clamped at `min`.
    Decrement,
}

/// Number entity option fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum NumberOptionField {
    /// Minimum value (inclusive). Default: 0, `null`: no lower limit.
    Min,
    /// Maximum value (inclusive). Default: 100, `null`: no upper limit.
    Max,
    /// Step size between values. Default: 1, smallest step size: 0.000001
    Step,
    /// Number of decimal places to show in the UI: 0..6. If not set, the decimal places are
    /// derived from `step`, `min` and `max`.
    Decimals,
    /// Optional unit label of the value, shown next to the value in the UI.
    /// Default: unit of the device class.
    Unit,
    /// Hint for the preferred default representation in the UI. See [NumberDisplayMode].
    DisplayMode,
    /// If false, the current value cannot be read from the device. Default: true
    Readable,
}

/// Number entity device classes.
///
/// The device classes are kept in sync with the sensor entity device classes, unless a class only
/// makes sense for one of them, like the `date` and `timestamp` sensor device classes. There is no
/// automatic unit conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum NumberDeviceClass {
    /// Audio level in decibel, e.g. the volume, bass or treble of an AV receiver.
    AudioLevel,
    /// Battery charge level in %.
    Battery,
    /// Electrical current in ampere.
    Current,
    /// Time span, default unit: s. Supported units: `ms`, `s`, `min`, `h`, `d`.
    Duration,
    /// Energy in kilowatt-hour.
    Energy,
    /// Relative humidity in %.
    Humidity,
    /// Illuminance in lux.
    Illuminance,
    /// Power in watt or kilowatt.
    Power,
    /// Temperature, default unit: °C.
    Temperature,
    /// Voltage in volt.
    Voltage,
}

/// Number entity display mode: hint for the preferred default representation in the UI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum NumberDisplayMode {
    /// The UI chooses the representation based on the value range.
    #[default]
    Auto,
    /// Prefer a slider. Only applicable if `min` and `max` are set.
    Slider,
    /// Prefer a value field with increment and decrement buttons.
    Stepper,
}

/// Number entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum NumberAttribute {
    State,
    Value,
}

/// Web view entity features. This entity has no features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum WebviewFeature {}

/// Web view entity commands.
///
/// The commands are executed by the user interface of the Remote and are never sent to an
/// integration driver. In the Core-API, the command identifier has the entity type prefix, e.g.
/// `webview.open`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum WebviewCommand {
    /// Wake the display and show the web view fullscreen with its start page.
    Open,
    /// Reload the shown page, in the fullscreen web view or in the widget. No effect if the web
    /// view isn't shown.
    Reload,
    /// Clear the HTTP cache of all web views and reload the shown page.
    ClearCache,
    /// Clear all website data of all web views, then reload the shown page. Credentials entered in
    /// a login dialog are kept until the user interface restarts.
    ClearData,
}

/// Web view entity option fields. See [WebviewEntityOptions].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum WebviewOptionField {
    /// Start page of the web view: absolute `http://` or `https://` URL. Required.
    Url,
    /// Credentials sent to the origin of the `url` option. See [WebviewAuth].
    Auth,
    /// Exception for an invalid TLS certificate of the host of the `url` option. See [WebviewTls].
    Tls,
    /// Cookies set before the start page is loaded. See [WebviewCookie].
    Cookies,
    /// User agent of the web view. See [WebviewUserAgent].
    UserAgent,
    /// Page zoom in percent: 25..400. Default: 100. Can be overridden by the user.
    Zoom,
    /// Background color while the page is loading and behind transparent pages, as `#RRGGBB`.
    /// Default: white `#FFFFFF`.
    BackgroundColor,
    /// Show back, forward, reload and close controls in the fullscreen web view. Default: false.
    /// Can be overridden by the user.
    ShowNavigation,
    /// Reload the page every n seconds while it is shown: 0 = off, otherwise 10..86400.
    /// Default: 0. Can be overridden by the user.
    ReloadInterval,
    /// Function of single physical buttons in the fullscreen web view. See
    /// [WebviewButtonAction]. Can be overridden by the user.
    Buttons,
    /// Device state API for the pages of the web view: battery state, display state, power source,
    /// power profile and standby events. Default: false. Can be overridden by the user.
    DeviceApi,
}

/// Web view entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum WebviewAttribute {
    State,
}

/// Web view entity options.
///
/// The origin (scheme, host and port) of the `url` option is the scope of `auth`, `cookies` and
/// `tls`: they are never applied to another origin.
///
/// Secret options: `auth.password`, `auth.token`, `auth.header_value` and `cookies[].value`.
/// The Remote only hands them to its own user interface: Core-API responses omit the secret values
/// and contain the `has_*` flags instead. The derived `Debug` output contains the secret values.
///
/// See [web view entity documentation](https://github.com/unfoldedcircle/core-api/blob/main/doc/entities/entity_webview.md)
/// for more information.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Validate)]
pub struct WebviewEntityOptions {
    /// Start page of the web view. Absolute `http://` or `https://` URL, without user name and
    /// password. The URL is not a secret: don't put tokens in the query string.
    #[validate(length(min = 8, max = 2048, message = "Invalid length (min = 8, max = 2048)"))]
    #[validate(custom(function = "validate_webview_url"))]
    pub url: String,
    /// Credentials sent to the origin of the `url` option.
    #[validate(nested)]
    pub auth: Option<WebviewAuth>,
    /// Exception for an invalid TLS certificate of the host of the `url` option.
    #[validate(nested)]
    pub tls: Option<WebviewTls>,
    /// Cookies set before the start page is loaded, each time the web view is opened. At most 20.
    #[validate(length(max = 20, message = "Invalid length (max = 20)"))]
    #[validate(nested)]
    pub cookies: Option<Vec<WebviewCookie>>,
    /// User agent of the web view. Default: [WebviewUserAgent::Default].
    #[validate(custom(function = "validate_webview_user_agent"))]
    pub user_agent: Option<WebviewUserAgent>,
    /// Page zoom in percent: 25..400. Default: 100.
    #[validate(range(min = 25, max = 400))]
    pub zoom: Option<u16>,
    /// Background color while the page is loading and behind transparent pages, as `#RRGGBB`.
    /// Empty or not set: white `#FFFFFF`.
    #[validate(regex(path = "*REGEX_WEBVIEW_BACKGROUND_COLOR"))]
    pub background_color: Option<String>,
    /// Show back, forward, reload and close controls in the fullscreen web view. Default: false.
    pub show_navigation: Option<bool>,
    /// Reload the page every n seconds while it is shown: 0 = off, otherwise 10..86400.
    /// Default: 0.
    #[validate(custom(function = "validate_webview_reload_interval"))]
    pub reload_interval: Option<u32>,
    /// Function of single physical buttons in the fullscreen web view, by button identifier, see
    /// [WebviewButton]. Only contains the buttons which differ from the global web view settings
    /// of the Remote, which define the default actions.
    #[validate(custom(function = "validate_webview_buttons"))]
    pub buttons: Option<BTreeMap<String, WebviewButtonAction>>,
    /// Enable the device state API for all top-level pages of the web view: the battery state with
    /// `navigator.getBattery()`, the `freeze` and `resume` events on `document`, and
    /// `window.deviceHost` with the display state, the power source and the power profile. See
    /// [device state for web pages](https://github.com/unfoldedcircle/core-api/blob/main/doc/entities/entity_webview.md#device-state-for-web-pages).
    /// Default: false.
    pub device_api: Option<bool>,
}

impl WebviewEntityOptions {
    /// Create web view options with the given start page and default values for all other
    /// options.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            auth: None,
            tls: None,
            cookies: None,
            user_agent: None,
            zoom: None,
            background_color: None,
            show_navigation: None,
            reload_interval: None,
            buttons: None,
            device_api: None,
        }
    }
}

/// Web view authentication method.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum WebviewAuthType {
    /// No credentials.
    #[default]
    None,
    /// `username` and `password`, sent as answer to an HTTP authentication request (status 401)
    /// of the origin. Not sent preemptively.
    Basic,
    /// `token`, sent as `Authorization: Bearer <token>` header with every request to the origin.
    Bearer,
    /// `header_name` and `header_value`, sent as header with every request to the origin, e.g. an
    /// API key.
    Header,
}

/// Web view credentials. They are only sent to the origin of the `url` option.
///
/// `password`, `token` and `header_value` are secrets. Core-API responses omit them and contain
/// the `has_password`, `has_token` and `has_header_value` flags instead. In a Core-API update
/// request, a missing secret keeps the stored value and an empty string removes it.
///
/// The length of the secrets is checked without adding the value to the validation error.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Validate)]
#[validate(schema(
    function = "validate_webview_auth_secrets",
    skip_on_field_errors = false
))]
pub struct WebviewAuth {
    /// Authentication method.
    #[serde(rename = "type")]
    pub auth_type: WebviewAuthType,
    /// `basic`: user name, at most 256 characters.
    #[validate(length(max = 256, message = "Invalid length (max = 256)"))]
    pub username: Option<String>,
    /// `basic`: password, at most 256 characters. Secret.
    pub password: Option<String>,
    /// Set by the Remote in Core-API responses: a password is set.
    pub has_password: Option<bool>,
    /// `bearer`: token, at most 4096 characters. Secret.
    pub token: Option<String>,
    /// Set by the Remote in Core-API responses: a token is set.
    pub has_token: Option<bool>,
    /// `header`: name of the HTTP request header, e.g. `X-API-Key`.
    ///
    /// Not allowed: `Host`, `Cookie`, `Content-Length`, `Content-Type`, `Connection`,
    /// `Transfer-Encoding`, `Upgrade`, `Origin`, `Referer`, and names starting with `Proxy-` or
    /// `Sec-`.
    #[validate(length(min = 1, max = 64, message = "Invalid length (min = 1, max = 64)"))]
    #[validate(regex(path = "*REGEX_HTTP_HEADER_NAME"))]
    #[validate(custom(function = "validate_webview_header_name"))]
    pub header_name: Option<String>,
    /// `header`: value of the HTTP request header, at most 4096 characters. Secret.
    pub header_value: Option<String>,
    /// Set by the Remote in Core-API responses: a header value is set.
    pub has_header_value: Option<bool>,
}

/// Exception for an invalid TLS certificate of the host of the `url` option, e.g. a self-signed
/// certificate. The exception only applies to page loads from this host.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Validate)]
pub struct WebviewTls {
    /// SHA-256 fingerprint of the expected DER-encoded server certificate: 64 hexadecimal
    /// digits, optionally separated by `:`, case-insensitive. An invalid certificate is only
    /// accepted if its fingerprint matches.
    #[validate(regex(path = "*REGEX_WEBVIEW_CERTIFICATE_SHA256"))]
    pub certificate_sha256: Option<String>,
    /// Accept any invalid certificate of the host. Only used if `certificate_sha256` is not set.
    /// Default: false.
    pub allow_invalid_certificate: Option<bool>,
}

/// Cookie of a web view, set before the start page is loaded, each time the web view is opened.
///
/// The `value` is a secret. Core-API responses omit it and contain `has_value` instead. In a
/// Core-API update request, a cookie without `value` keeps the stored value of the cookie with
/// the same `name`, `domain` and `path`.
///
/// The length of the value is checked without adding the value to the validation error.
#[skip_serializing_none]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Validate)]
#[validate(schema(
    function = "validate_webview_cookie_secrets",
    skip_on_field_errors = false
))]
pub struct WebviewCookie {
    /// Cookie name.
    #[validate(length(min = 1, max = 256, message = "Invalid length (min = 1, max = 256)"))]
    pub name: String,
    /// Cookie value according to RFC 6265, at most 4096 characters. Secret. Required in the
    /// entity definition of an integration driver.
    pub value: Option<String>,
    /// Set by the Remote in Core-API responses: a value is set.
    pub has_value: Option<bool>,
    /// Domain of the cookie: the host of the `url` option or a parent domain of it. If not set,
    /// the cookie is only sent to the host of the `url` option.
    #[validate(length(max = 255, message = "Invalid length (max = 255)"))]
    pub domain: Option<String>,
    /// Path of the cookie. Default: `/`.
    #[validate(length(max = 1024, message = "Invalid length (max = 1024)"))]
    pub path: Option<String>,
    /// Only send the cookie over HTTPS. Default: `true` for an `https://` URL, `false` otherwise.
    pub secure: Option<bool>,
    /// Hide the cookie from scripts of the page. Default: false.
    pub http_only: Option<bool>,
    /// Expiry date. If not set, the cookie is a session cookie.
    pub expires: Option<DateTime<Utc>>,
}

impl WebviewCookie {
    /// Create a session cookie for the host of the `url` option.
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: Some(value.into()),
            has_value: None,
            domain: None,
            path: None,
            secure: None,
            http_only: None,
            expires: None,
        }
    }
}

/// User agent of a web view, sent in the `User-Agent` header and returned in
/// `navigator.userAgent`.
///
/// Serialized as `default`, `mobile`, `desktop` or the custom user agent string.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum WebviewUserAgent {
    /// The user agent of the Remote, which identifies the Remote and its firmware version.
    #[default]
    Default,
    /// The user agent of a common mobile browser, e.g. to get the mobile layout of a page.
    Mobile,
    /// The user agent of a common desktop browser, e.g. to get the desktop layout of a page.
    Desktop,
    /// Custom user agent string, at most 256 characters.
    Other(String),
}

impl WebviewUserAgent {
    pub fn as_str(&self) -> &str {
        self.as_ref()
    }
}

impl AsRef<str> for WebviewUserAgent {
    fn as_ref(&self) -> &str {
        match self {
            WebviewUserAgent::Default => "default",
            WebviewUserAgent::Mobile => "mobile",
            WebviewUserAgent::Desktop => "desktop",
            WebviewUserAgent::Other(s) => s.as_str(),
        }
    }
}

impl From<&str> for WebviewUserAgent {
    fn from(s: &str) -> Self {
        match s {
            "default" => WebviewUserAgent::Default,
            "mobile" => WebviewUserAgent::Mobile,
            "desktop" => WebviewUserAgent::Desktop,
            other => WebviewUserAgent::Other(other.to_owned()),
        }
    }
}

impl Serialize for WebviewUserAgent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for WebviewUserAgent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(WebviewUserAgent::from(&s[..]))
    }
}

/// Physical button of the Remote which can be changed in the fullscreen web view, with the same
/// identifier as in the button mapping of an activity.
///
/// Not every Remote model has all buttons: [WebviewButton::Red], [WebviewButton::Green],
/// [WebviewButton::Yellow] and [WebviewButton::Blue] are only on the Remote Two,
/// [WebviewButton::Record], [WebviewButton::Stop] and [WebviewButton::Menu] only on the Remote 3.
/// The buttons in [WEBVIEW_FIXED_BUTTONS] can't be changed.
///
/// [WebviewButton::Home] closes the web view and shows the home screen by default
/// ([WebviewButtonFunction::Home]). It can have another action, e.g. the key
/// [WebviewButtonKey::BrowserHome] for a page which handles HOME itself, but not
/// [WebviewButtonAction::Pass]. A long press of HOME always closes the web view, whatever its
/// action. With another action than [WebviewButtonFunction::Home], a short press of HOME acts when
/// HOME is released, and a held HOME doesn't repeat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum WebviewButton {
    Back,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
    DpadMiddle,
    VolumeUp,
    VolumeDown,
    ChannelUp,
    ChannelDown,
    Mute,
    Prev,
    Play,
    Next,
    Stop,
    Record,
    Menu,
    Red,
    Green,
    Yellow,
    Blue,
    /// HOME: [WebviewButtonAction::Pass] isn't allowed. Requires Remote firmware 2.15.0 or newer.
    Home,
}

/// Physical buttons with a fixed function in the web view, which can't be changed: `POWER` and
/// `VOICE` keep their normal function.
pub const WEBVIEW_FIXED_BUTTONS: [&str; 2] = ["POWER", "VOICE"];

/// Action of a physical button in the fullscreen web view.
///
/// Serialized as an object with the `action` field, e.g. `{ "action": "function", "function":
/// "zoom_in" }`, `{ "action": "key", "key": "ChannelUp" }` or `{ "action": "pass" }`.
///
/// A held button repeats key events and the functions [WebviewButtonFunction::ScrollUp],
/// [WebviewButtonFunction::ScrollDown], [WebviewButtonFunction::PageUp] and
/// [WebviewButtonFunction::PageDown]. All other functions act once per press.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
#[serde(try_from = "WebviewButtonActionObject")]
pub enum WebviewButtonAction {
    /// The button keeps its function in the layer below the web view: the button mapping of the
    /// activity if the web view is shown on top of an activity, otherwise the function of the
    /// button on the screen below.
    Pass,
    /// A web view function.
    Function { function: WebviewButtonFunction },
    /// A key event sent to the page.
    Key { key: WebviewButtonKey },
}

/// Deserialization form of [WebviewButtonAction]: `function` and `key` are only allowed for
/// their action. A unit variant of an internally tagged enum would accept them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WebviewButtonActionObject {
    action: WebviewButtonActionName,
    function: Option<WebviewButtonFunction>,
    key: Option<WebviewButtonKey>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum WebviewButtonActionName {
    Pass,
    Function,
    Key,
}

impl TryFrom<WebviewButtonActionObject> for WebviewButtonAction {
    type Error = &'static str;

    fn try_from(value: WebviewButtonActionObject) -> Result<Self, Self::Error> {
        use WebviewButtonActionName as Name;
        // A field which isn't allowed for the action is reported before a missing field, and the
        // error always names it.
        match (value.action, value.function, value.key) {
            (Name::Pass, None, None) => Ok(Self::Pass),
            (Name::Function, Some(function), None) => Ok(Self::Function { function }),
            (Name::Key, None, Some(key)) => Ok(Self::Key { key }),
            (Name::Pass, Some(_), Some(_)) => {
                Err("fields `function` and `key` are not allowed for the pass action")
            }
            (Name::Pass | Name::Key, Some(_), _) => {
                Err("field `function` is only allowed for the function action")
            }
            (Name::Pass | Name::Function, _, Some(_)) => {
                Err("field `key` is only allowed for the key action")
            }
            (Name::Function, None, None) => Err("missing field `function`"),
            (Name::Key, None, None) => Err("missing field `key`"),
        }
    }
}

/// Web view function of a physical button. See [WebviewButtonAction::Function].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum WebviewButtonFunction {
    /// Zoom the page in by one step. The changed zoom isn't saved to the entity.
    ZoomIn,
    /// Zoom the page out by one step. The changed zoom isn't saved to the entity.
    ZoomOut,
    /// Zoom back to the effective `zoom` option of the web view.
    ZoomReset,
    /// Scroll the page up by a small step.
    ScrollUp,
    /// Scroll the page down by a small step.
    ScrollDown,
    /// Scroll the page up by one screen.
    PageUp,
    /// Scroll the page down by one screen.
    PageDown,
    /// Scroll to the top of the page.
    Top,
    /// Scroll to the bottom of the page.
    Bottom,
    /// Go back in the history of the web view.
    Back,
    /// Go forward in the history of the web view.
    Forward,
    /// Go back in the history, or close the web view on its first page.
    BackOrClose,
    /// Reload the page.
    Reload,
    /// Stop loading the page.
    Stop,
    /// Close the web view and return to the previous screen.
    Close,
    /// Close the web view, together with the activity screen or other screen below it, and show
    /// the home screen. The default action of [WebviewButton::Home]. Requires Remote firmware
    /// 2.15.0 or newer.
    Home,
    /// Show or hide the navigation controls. The change isn't saved to the entity.
    ToggleNavigation,
    /// Move the focus to the next element of the page, like `Tab` on a keyboard.
    FocusNext,
    /// Move the focus to the previous element of the page, like `Shift+Tab` on a keyboard.
    FocusPrevious,
    /// The button does nothing.
    None,
}

/// Key event of a physical button, sent to the page. See [WebviewButtonAction::Key].
///
/// Serialized as the `KeyboardEvent.key` value of the
/// [UI Events key values](https://www.w3.org/TR/uievents-key/), which is the variant name, e.g.
/// `ArrowUp`. The page receives a real key event with this `key`. Its `code` is the
/// [UI Events code value](https://www.w3.org/TR/uievents-code/) of the corresponding keyboard key
/// where one exists, otherwise `Unidentified`: for `Exit`, `ChannelUp`, `ChannelDown`,
/// `MediaPlay`, `MediaPause`, `MediaRecord`, `MediaRewind`, `MediaFastForward` and the color keys.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    AsRefStr,
    Display,
    EnumString,
    VariantNames,
)] // strum_macros
pub enum WebviewButtonKey {
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Enter,
    Escape,
    Backspace,
    Tab,
    PageUp,
    PageDown,
    Home,
    End,
    ContextMenu,
    BrowserBack,
    BrowserForward,
    BrowserRefresh,
    BrowserStop,
    /// Requires Remote firmware 2.15.0 or newer.
    BrowserHome,
    Exit,
    AudioVolumeUp,
    AudioVolumeDown,
    AudioVolumeMute,
    ChannelUp,
    ChannelDown,
    MediaPlayPause,
    MediaPlay,
    MediaPause,
    MediaStop,
    MediaRecord,
    MediaRewind,
    MediaFastForward,
    MediaTrackPrevious,
    MediaTrackNext,
    ColorF0Red,
    ColorF1Green,
    ColorF2Yellow,
    ColorF3Blue,
}

/// Request headers which can't be set with the `header` web view authentication, in lower case.
/// Names starting with `proxy-` or `sec-` are not allowed either.
const WEBVIEW_FORBIDDEN_HEADER_NAMES: [&str; 9] = [
    "host",
    "cookie",
    "content-length",
    "content-type",
    "connection",
    "transfer-encoding",
    "upgrade",
    "origin",
    "referer",
];

fn validate_webview_url(url: &str) -> Result<(), ValidationError> {
    let has_http_scheme = url
        .get(..7)
        .is_some_and(|s| s.eq_ignore_ascii_case("http://"))
        || url
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("https://"));
    if !has_http_scheme {
        return Err(ValidationError::new("url")
            .with_message("Only absolute http:// and https:// URLs are supported".into()));
    }
    let parsed = url::Url::parse(url)
        .map_err(|_| ValidationError::new("url").with_message("Invalid URL".into()))?;
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(ValidationError::new("url").with_message(
            "User name and password are not allowed in the URL, use the auth option".into(),
        ));
    }
    Ok(())
}

fn validate_webview_user_agent(user_agent: &WebviewUserAgent) -> Result<(), ValidationError> {
    let len = user_agent.as_str().chars().count();
    if !(1..=256).contains(&len) {
        return Err(ValidationError::new("length")
            .with_message("Invalid length (min = 1, max = 256)".into()));
    }
    Ok(())
}

fn validate_webview_reload_interval(interval: u32) -> Result<(), ValidationError> {
    if interval == 0 || (10..=86400).contains(&interval) {
        Ok(())
    } else {
        Err(ValidationError::new("range")
            .with_message("Invalid reload interval: 0 = off, otherwise 10..86400".into()))
    }
}

/// Only the buttons of [WebviewButton] can be changed: an unknown button, one of
/// [WEBVIEW_FIXED_BUTTONS], or [WebviewButtonAction::Pass] for [WebviewButton::Home], is refused.
fn validate_webview_buttons(
    buttons: &BTreeMap<String, WebviewButtonAction>,
) -> Result<(), ValidationError> {
    for (button, action) in buttons {
        let message = match WebviewButton::from_str(button) {
            Ok(WebviewButton::Home) if *action == WebviewButtonAction::Pass => {
                Some(format!("The pass action isn't allowed for button {button}"))
            }
            Ok(_) => None,
            Err(_) if WEBVIEW_FIXED_BUTTONS.contains(&button.as_str()) => Some(format!(
                "Button {button} has a fixed function in the web view"
            )),
            Err(_) => Some(format!("Unknown button {button}")),
        };
        if let Some(message) = message {
            let mut err = ValidationError::new("button").with_message(message.into());
            err.add_param("button".into(), button);
            return Err(err);
        }
    }
    Ok(())
}

fn validate_webview_header_name(name: &str) -> Result<(), ValidationError> {
    let name = name.to_ascii_lowercase();
    if WEBVIEW_FORBIDDEN_HEADER_NAMES.contains(&name.as_str())
        || name.starts_with("proxy-")
        || name.starts_with("sec-")
    {
        return Err(ValidationError::new("not_allowed")
            .with_message("This header name can't be set".into()));
    }
    Ok(())
}

/// Length check of a secret value.
///
/// The validator derive macros add the field value to a validation error. Secrets are checked
/// here instead, and the error only contains the field name and the maximum length.
fn validate_secret_length(
    field: &'static str,
    value: Option<&String>,
    max: usize,
) -> Result<(), ValidationError> {
    match value {
        Some(value) if value.chars().count() > max => {
            let mut err = ValidationError::new("length")
                .with_message(format!("Invalid length of {field} (max = {max})").into());
            err.add_param("field".into(), &field);
            err.add_param("max".into(), &max);
            Err(err)
        }
        _ => Ok(()),
    }
}

fn validate_webview_auth_secrets(auth: &WebviewAuth) -> Result<(), ValidationError> {
    validate_secret_length("password", auth.password.as_ref(), 256)?;
    validate_secret_length("token", auth.token.as_ref(), 4096)?;
    validate_secret_length("header_value", auth.header_value.as_ref(), 4096)
}

fn validate_webview_cookie_secrets(cookie: &WebviewCookie) -> Result<(), ValidationError> {
    validate_secret_length("value", cookie.value.as_ref(), 4096)
}

/// Video stream entity features. This entity has no features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VideoStreamFeature {}

/// Video stream entity commands.
///
/// The commands are executed by the user interface of the Remote and are never sent to an
/// integration driver. In the Core-API, the command identifier has the entity type prefix, e.g.
/// `video_stream.open`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VideoStreamCommand {
    /// Wake the display and show the video stream fullscreen. See [VideoStreamOpenParams].
    Open,
    /// Close the fullscreen video stream. No effect if it isn't shown in fullscreen.
    Close,
}

/// Parameters of [VideoStreamCommand::Open].
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Validate)]
pub struct VideoStreamOpenParams {
    /// Close the video stream automatically after n seconds: 5..3600. Not set: it stays open.
    #[validate(range(min = 5, max = 3600, message = "Invalid duration: 5..3600"))]
    pub duration: Option<u32>,
}

/// Video stream entity option fields. See [VideoStreamEntityOptions].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VideoStreamOptionField {
    /// Address of the stream: absolute `rtsp://`, `rtsps://`, `http://` or `https://` URL. An
    /// integration driver without this option delivers the address when the stream is opened.
    Url,
    /// Type of an HTTP stream. See [VideoStreamType].
    Type,
    /// Still picture of the camera: absolute `http://` or `https://` URL.
    SnapshotUrl,
    /// Load a still picture again every n seconds while it is shown: 1..3600. Default: 5.
    SnapshotInterval,
    /// Credentials sent to the host of the `url` option. See [VideoStreamAuth].
    Auth,
    /// Exception for an invalid TLS certificate of the host of the `url` option. See
    /// [VideoStreamTls].
    Tls,
    /// Sound of the stream. See [VideoStreamAudio]. Can be overridden by the user.
    Audio,
    /// How the picture fits into its area. See [VideoStreamFit]. Can be overridden by the user.
    Fit,
    /// Open the fullscreen stream turned by 90 degrees. Default: false. Can be overridden by the
    /// user.
    Landscape,
    /// Keep the display on for n seconds after the last input: 0..3600. Default: 120. Can be
    /// overridden by the user.
    KeepAwake,
}

/// Video stream entity attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VideoStreamAttribute {
    State,
}

/// Type of an `http://` or `https://` video stream. Not used for `rtsp://` and `rtsps://`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VideoStreamType {
    /// Detected from the address and the content type of the answer.
    #[default]
    Auto,
    /// HTTP Live Streaming playlist.
    Hls,
    /// Endless sequence of JPEG pictures, `multipart/x-mixed-replace`.
    Mjpeg,
    /// A still picture, loaded again every `snapshot_interval` seconds.
    Snapshot,
}

/// Sound of a video stream.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VideoStreamAudio {
    /// Starts without sound, the user can switch it on in fullscreen.
    #[default]
    Muted,
    /// Starts with sound.
    On,
    /// The sound is never played, and there is no sound control.
    Off,
}

/// How the picture of a video stream fits into its area. The proportions are always kept.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VideoStreamFit {
    /// The whole picture is visible, with bars at two sides.
    #[default]
    Contain,
    /// The picture fills the area, and is cut at two sides.
    Cover,
}

/// Video stream entity options.
///
/// The host of the `url` option is the scope of `auth` and `tls`: they are never applied to
/// another host. Without `url`, it is the host of `snapshot_url`.
///
/// Secret options: `auth.password`, `auth.token` and `auth.header_value`. The Remote only hands
/// them to its own user interface: Core-API responses omit the secret values and contain the
/// `has_*` flags instead.
///
/// The `Debug` output and the validation errors never contain a secret value, nor the path and
/// the query of an address, which can contain a token.
///
/// See [video stream entity documentation](https://github.com/unfoldedcircle/core-api/blob/main/doc/entities/entity_video_stream.md)
/// for more information.
#[skip_serializing_none]
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoStreamEntityOptions {
    /// Address of the stream. Absolute `rtsp://`, `rtsps://`, `http://` or `https://` URL, without
    /// user name and password, 8 to 2048 characters. The URL is not a secret: use `{token}` in the
    /// path or the query and [VideoStreamAuthType::Url] for a token.
    ///
    /// Required for a user-defined video stream. An integration driver can omit it: the Remote
    /// then requests the address with `get_video_stream_source` when the stream is opened.
    pub url: Option<String>,
    /// Type of an HTTP stream. Default: [VideoStreamType::Auto].
    #[serde(rename = "type")]
    pub stream_type: Option<VideoStreamType>,
    /// Still picture of the camera, JPEG or PNG: absolute `http://` or `https://` URL, at most
    /// 2048 characters. Shown while the stream connects, and in a widget which doesn't show the
    /// live picture. Empty: no still picture.
    pub snapshot_url: Option<String>,
    /// Load a still picture again every n seconds while it is shown: 1..3600. Default: 5.
    pub snapshot_interval: Option<u32>,
    /// Credentials sent to the host of the `url` option.
    pub auth: Option<VideoStreamAuth>,
    /// Exception for an invalid TLS certificate of the host of the `url` option.
    pub tls: Option<VideoStreamTls>,
    /// Sound of the stream. Default: [VideoStreamAudio::Muted].
    pub audio: Option<VideoStreamAudio>,
    /// How the picture fits into its area. Default: [VideoStreamFit::Contain].
    pub fit: Option<VideoStreamFit>,
    /// Open the fullscreen stream turned by 90 degrees. Default: false.
    pub landscape: Option<bool>,
    /// Keep the display on for n seconds after the last touch or button press while the stream
    /// plays in fullscreen: 0..3600. Default: 120.
    pub keep_awake: Option<u32>,
}

impl VideoStreamEntityOptions {
    /// Create video stream options with the given address and default values for all other
    /// options.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: Some(url.into()),
            ..Default::default()
        }
    }
}

impl fmt::Debug for VideoStreamEntityOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VideoStreamEntityOptions")
            .field("url", &self.url.as_deref().map(url_for_debug))
            .field("stream_type", &self.stream_type)
            .field(
                "snapshot_url",
                &self.snapshot_url.as_deref().map(url_for_debug),
            )
            .field("snapshot_interval", &self.snapshot_interval)
            .field("auth", &self.auth)
            .field("tls", &self.tls)
            .field("audio", &self.audio)
            .field("fit", &self.fit)
            .field("landscape", &self.landscape)
            .field("keep_awake", &self.keep_awake)
            .finish()
    }
}

/// The error codes are `required`, `invalid`, `length` and `range`. The errors of `auth` and `tls`
/// are nested errors of their fields.
impl Validate for VideoStreamEntityOptions {
    fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = video_stream_address_errors(
            self.url.as_deref(),
            self.snapshot_url.as_deref(),
            self.auth.as_ref(),
            self.tls.as_ref(),
        );
        if self
            .snapshot_interval
            .is_some_and(|v| !(1..=3600).contains(&v))
        {
            errors.add("snapshot_interval", range_error(1, 3600));
        }
        if self.keep_awake.is_some_and(|v| v > 3600) {
            errors.add("keep_awake", range_error(0, 3600));
        }
        errors_to_result(errors)
    }
}

/// User overrides of a video stream from an integration driver: the options in `options.user`
/// which take precedence over the options of the driver. No other option can be overridden.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct VideoStreamUserOptions {
    pub audio: Option<VideoStreamAudio>,
    pub fit: Option<VideoStreamFit>,
    pub landscape: Option<bool>,
    /// 0..3600 seconds.
    #[validate(range(min = 0, max = 3600, message = "Invalid value: 0..3600"))]
    pub keep_awake: Option<u32>,
}

/// Video stream authentication method.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum VideoStreamAuthType {
    /// No credentials.
    #[default]
    None,
    /// `username` and `password`, sent as answer to a Basic or Digest authentication request of an
    /// RTSP or HTTP server.
    Basic,
    /// `token`, sent as `Authorization: Bearer <token>` header with every HTTP request. Not for
    /// RTSP.
    Bearer,
    /// `header_name` and `header_value`, sent as header with every HTTP request. Not for RTSP.
    Header,
    /// `token` replaces every `{token}` in the path and the query of the addresses.
    Url,
}

/// Video stream credentials. They are only sent to the host of the `url` option.
///
/// `password`, `token` and `header_value` are secrets. Core-API responses omit them and contain
/// the `has_password`, `has_token` and `has_header_value` flags instead. In a Core-API update
/// request, a missing secret keeps the stored value and an empty string removes it.
///
/// The `Debug` output and the validation errors never contain a secret value.
#[skip_serializing_none]
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoStreamAuth {
    /// Authentication method.
    #[serde(rename = "type")]
    pub auth_type: VideoStreamAuthType,
    /// `basic`: user name, at most 256 characters. Required for `basic`.
    pub username: Option<String>,
    /// `basic`: password, at most 256 characters. Secret.
    pub password: Option<String>,
    /// Set by the Remote in Core-API responses: a password is set.
    pub has_password: Option<bool>,
    /// `bearer` and `url`: token, at most 4096 characters. Secret.
    ///
    /// - `bearer`: visible ASCII characters, spaces and tabs, without a space or a tab at the start
    ///   or the end.
    /// - `url`: characters which are allowed in the path and the query of a URL. The token is
    ///   inserted unchanged.
    pub token: Option<String>,
    /// Set by the Remote in Core-API responses: a token is set.
    pub has_token: Option<bool>,
    /// `header`: name of the HTTP request header, e.g. `X-API-Key`, at most 64 characters.
    ///
    /// Not allowed: `Host`, `Cookie`, `Cookie2`, `Content-Length`, `Content-Type`, `Connection`,
    /// `Keep-Alive`, `Transfer-Encoding`, `Upgrade`, `TE`, `Trailer`, `Expect`, `Origin`,
    /// `Referer`, `User-Agent`, and names starting with `Proxy-` or `Sec-`.
    pub header_name: Option<String>,
    /// `header`: value of the HTTP request header, at most 4096 characters. Visible ASCII
    /// characters, spaces and tabs, without a space or a tab at the start or the end. Secret.
    pub header_value: Option<String>,
    /// Set by the Remote in Core-API responses: a header value is set.
    pub has_header_value: Option<bool>,
}

impl fmt::Debug for VideoStreamAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn hidden(secret: &Option<String>) -> Option<&'static str> {
            secret.as_ref().map(|_| "***")
        }

        f.debug_struct("VideoStreamAuth")
            .field("auth_type", &self.auth_type)
            .field("username", &self.username)
            .field("password", &hidden(&self.password))
            .field("has_password", &self.has_password)
            .field("token", &hidden(&self.token))
            .field("has_token", &self.has_token)
            .field("header_name", &self.header_name)
            .field("header_value", &hidden(&self.header_value))
            .field("has_header_value", &self.has_header_value)
            .finish()
    }
}

/// See [VideoStreamEntityOptions] for the error codes.
impl Validate for VideoStreamAuth {
    fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = ValidationErrors::new();
        for (field, value, max) in [
            ("username", &self.username, 256),
            ("password", &self.password, 256),
            ("token", &self.token, 4096),
            ("header_name", &self.header_name, 64),
            ("header_value", &self.header_value, 4096),
        ] {
            if value.as_ref().is_some_and(|v| v.chars().count() > max) {
                errors.add(field, length_error(0, max));
            }
        }

        if self.auth_type == VideoStreamAuthType::Basic
            && self.username.as_deref().is_none_or(str::is_empty)
        {
            errors.add(
                "username",
                ValidationError::new("required")
                    .with_message("Basic authentication needs a user name".into()),
            );
        }
        if self
            .header_name
            .as_deref()
            .is_some_and(|name| !is_video_stream_header_name(name))
        {
            errors.add("header_name", invalid_error("This header can't be set"));
        }
        if let Some(token) = self.token.as_deref() {
            if self.auth_type == VideoStreamAuthType::Url {
                if !token.chars().all(is_url_character) {
                    errors.add(
                        "token",
                        invalid_error("Only characters which are allowed in a URL"),
                    );
                }
            } else if !is_header_value(token) {
                errors.add("token", invalid_error(HEADER_VALUE_MESSAGE));
            }
        }
        if self
            .header_value
            .as_deref()
            .is_some_and(|value| !is_header_value(value))
        {
            errors.add("header_value", invalid_error(HEADER_VALUE_MESSAGE));
        }
        errors_to_result(errors)
    }
}

/// Exception for an invalid TLS certificate of the host of the `url` option, e.g. a self-signed
/// certificate.
#[skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoStreamTls {
    /// SHA-256 fingerprint of the expected DER-encoded server certificate: 64 hexadecimal
    /// digits, optionally separated by `:`, case-insensitive. An invalid certificate is only
    /// accepted if its fingerprint matches.
    pub certificate_sha256: Option<String>,
    /// Accept any invalid certificate of the host. Only used if `certificate_sha256` is not set.
    /// Default: false.
    pub allow_invalid_certificate: Option<bool>,
}

/// See [VideoStreamEntityOptions] for the error codes.
impl Validate for VideoStreamTls {
    fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = ValidationErrors::new();
        if self
            .certificate_sha256
            .as_deref()
            .is_some_and(|v| !REGEX_WEBVIEW_CERTIFICATE_SHA256.is_match(v))
        {
            errors.add(
                "certificate_sha256",
                invalid_error("A SHA-256 fingerprint has 64 hexadecimal digits"),
            );
        }
        errors_to_result(errors)
    }
}

/// Placeholder in the addresses of a video stream, see [VideoStreamAuthType::Url].
const VIDEO_STREAM_TOKEN_PLACEHOLDER: &str = "{token}";

/// Request headers which can't be set with the `header` video stream authentication, in lower
/// case, in addition to the ones of [validate_webview_header_name].
const VIDEO_STREAM_FORBIDDEN_HEADER_NAMES: [&str; 6] = [
    "cookie2",
    "expect",
    "keep-alive",
    "te",
    "trailer",
    "user-agent",
];

const HEADER_VALUE_MESSAGE: &str = "Only visible ASCII characters, spaces and tabs, without a space or a tab at the start or the end";

/// Check the address of a video stream with everything that is needed to connect to it: for the
/// entity options and for the address which an integration driver delivers on demand.
///
/// The errors never contain a value: an address can contain a token.
pub(crate) fn video_stream_address_errors(
    url: Option<&str>,
    snapshot_url: Option<&str>,
    auth: Option<&VideoStreamAuth>,
    tls: Option<&VideoStreamTls>,
) -> ValidationErrors {
    let snapshot_url = snapshot_url.filter(|url| !url.is_empty());

    let mut errors = ValidationErrors::new();
    if let Some(error) =
        url.and_then(|url| video_stream_url_error(url, &["rtsp", "rtsps", "http", "https"]))
    {
        errors.add("url", error);
    }
    if let Some(error) =
        snapshot_url.and_then(|url| video_stream_url_error(url, &["http", "https"]))
    {
        errors.add("snapshot_url", error);
    }

    if let Some(auth) = auth {
        let mut auth_errors = auth.validate().err().unwrap_or_default();
        match auth.auth_type {
            VideoStreamAuthType::Bearer | VideoStreamAuthType::Header
                if url.is_some_and(is_rtsp_url) =>
            {
                auth_errors.add(
                    "type",
                    invalid_error("An RTSP address can't be used with a request header"),
                );
            }
            VideoStreamAuthType::Url
                if ![url, snapshot_url]
                    .into_iter()
                    .flatten()
                    .any(has_token_placeholder) =>
            {
                errors.add(
                    if url.is_none() && snapshot_url.is_some() {
                        "snapshot_url"
                    } else {
                        "url"
                    },
                    invalid_error("{token} is missing in the path or the query"),
                );
            }
            _ => {}
        }
        errors.merge_self("auth", errors_to_result(auth_errors));
    }
    if let Some(tls) = tls {
        errors.merge_self("tls", tls.validate());
    }
    errors
}

fn video_stream_url_error(url: &str, schemes: &[&str]) -> Option<ValidationError> {
    if !(8..=2048).contains(&url.chars().count()) {
        return Some(length_error(8, 2048));
    }
    // the parser ignores or encodes them, but the address is used unchanged
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Some(invalid_error(
            "Spaces and control characters are not allowed",
        ));
    }
    let Some((scheme, rest)) = url.split_once("://") else {
        return Some(invalid_error("Only absolute URLs are supported"));
    };
    if !schemes.iter().any(|s| s.eq_ignore_ascii_case(scheme)) {
        return Some(
            ValidationError::new("invalid")
                .with_message(format!("Supported URL schemes: {}", schemes.join(", ")).into()),
        );
    }
    let host_end = rest.find(['/', '\\', '?', '#']).unwrap_or(rest.len());
    if rest[..host_end].contains(VIDEO_STREAM_TOKEN_PLACEHOLDER) {
        return Some(invalid_error("{token} is not allowed in the host"));
    }
    match url::Url::parse(url) {
        Ok(url) if url.host_str().is_none_or(str::is_empty) => {
            Some(invalid_error("The host is missing"))
        }
        Ok(url) if !url.username().is_empty() || url.password().is_some() => Some(invalid_error(
            "User name and password are not allowed in the URL, use the auth option",
        )),
        Ok(_) => None,
        Err(_) => Some(invalid_error("Invalid URL")),
    }
}

fn is_rtsp_url(url: &str) -> bool {
    url.split_once("://").is_some_and(|(scheme, _)| {
        scheme.eq_ignore_ascii_case("rtsp") || scheme.eq_ignore_ascii_case("rtsps")
    })
}

/// The placeholder is replaced in the path and the query, not in the fragment.
fn has_token_placeholder(url: &str) -> bool {
    url.split('#')
        .next()
        .is_some_and(|url| url.contains(VIDEO_STREAM_TOKEN_PLACEHOLDER))
}

fn is_video_stream_header_name(name: &str) -> bool {
    REGEX_HTTP_HEADER_NAME.is_match(name)
        && validate_webview_header_name(name).is_ok()
        && !VIDEO_STREAM_FORBIDDEN_HEADER_NAMES.contains(&name.to_ascii_lowercase().as_str())
}

/// Visible ASCII characters, spaces and tabs, without a space or a tab at the start or the end.
fn is_header_value(value: &str) -> bool {
    value.chars().all(|c| c == '\t' || (' '..='~').contains(&c))
        && !value.starts_with([' ', '\t'])
        && !value.ends_with([' ', '\t'])
}

/// A character of the path or the query of a URL (RFC 3986), including `%`.
fn is_url_character(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~:/?@!$&'()*+,;=%".contains(c)
}

fn invalid_error(message: &'static str) -> ValidationError {
    ValidationError::new("invalid").with_message(message.into())
}

fn range_error(min: u32, max: u32) -> ValidationError {
    let mut error =
        ValidationError::new("range").with_message(format!("Invalid value: {min}..{max}").into());
    error.add_param("min".into(), &min);
    error.add_param("max".into(), &max);
    error
}

fn length_error(min: usize, max: usize) -> ValidationError {
    let mut error = ValidationError::new("length")
        .with_message(format!("Invalid length (min = {min}, max = {max})").into());
    error.add_param("min".into(), &min);
    error.add_param("max".into(), &max);
    error
}

pub(crate) fn errors_to_result(errors: ValidationErrors) -> Result<(), ValidationErrors> {
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// An address for the `Debug` output: only scheme, host and port. The path and the query can
/// contain a token.
pub(crate) fn url_for_debug(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(url) => {
            let port = url.port().map(|p| format!(":{p}")).unwrap_or_default();
            format!(
                "{}://{}{port}/***",
                url.scheme(),
                url.host_str().unwrap_or_default()
            )
        }
        Err(_) => "***".into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::{AudioConfiguration, MediaPlayerCommand, MediaPlayerFeature, SampleFormat};
    use serde::{Deserialize, Serialize};
    use std::str::FromStr;
    use validator::Validate;

    // make sure DPad variant is serialized as `dpad` and not as `d_pad`
    #[test]
    fn deserialize_mediaplayer_feature_with_strum() {
        let feature = MediaPlayerFeature::DPad;
        assert_eq!("dpad", feature.as_ref());
        assert_eq!(feature, MediaPlayerFeature::from_str("dpad").unwrap());
    }

    #[test]
    fn mediaplayer_grouping_names() {
        use crate::MediaPlayerAttribute;

        assert_eq!("grouping", MediaPlayerFeature::Grouping.as_ref());
        assert_eq!("join", MediaPlayerCommand::Join.as_ref());
        assert_eq!("unjoin", MediaPlayerCommand::Unjoin.as_ref());
        assert_eq!("set_group", MediaPlayerCommand::SetGroup.as_ref());
        assert_eq!("group_members", MediaPlayerAttribute::GroupMembers.as_ref());
        assert_eq!(
            "group_candidates",
            MediaPlayerAttribute::GroupCandidates.as_ref()
        );
    }

    #[test]
    fn mediaplayer_group_volume_names() {
        use crate::MediaPlayerAttribute;

        assert_eq!("group_volume", MediaPlayerFeature::GroupVolume.as_ref());
        assert_eq!("group_mute", MediaPlayerFeature::GroupMute.as_ref());
        assert_eq!("group_volume", MediaPlayerCommand::GroupVolume.as_ref());
        assert_eq!(
            "group_volume_up",
            MediaPlayerCommand::GroupVolumeUp.as_ref()
        );
        assert_eq!(
            "group_volume_down",
            MediaPlayerCommand::GroupVolumeDown.as_ref()
        );
        assert_eq!("group_mute", MediaPlayerCommand::GroupMute.as_ref());
        assert_eq!("group_unmute", MediaPlayerCommand::GroupUnmute.as_ref());
        assert_eq!(
            "group_mute_toggle",
            MediaPlayerCommand::GroupMuteToggle.as_ref()
        );
        assert_eq!("group_volume", MediaPlayerAttribute::GroupVolume.as_ref());
        assert_eq!("group_muted", MediaPlayerAttribute::GroupMuted.as_ref());
    }

    #[test]
    fn mediaplayer_transfer_names() {
        use crate::MediaPlayerAttribute;

        assert_eq!(
            "transfer_playback",
            MediaPlayerFeature::TransferPlayback.as_ref()
        );
        assert_eq!(
            "transfer_playback",
            MediaPlayerCommand::TransferPlayback.as_ref()
        );
        assert_eq!(
            "transfer_sources",
            MediaPlayerAttribute::TransferSources.as_ref()
        );
    }

    #[test]
    fn group_member_name_and_fixed_are_optional() {
        use crate::GroupMember;

        let member: GroupMember =
            serde_json::from_str(r#"{"entity_id": "media_player.kitchen"}"#).unwrap();
        assert_eq!("media_player.kitchen", member.entity_id);
        assert_eq!(None, member.name);
        assert_eq!(None, member.fixed);
        assert!(member.validate().is_ok());
        assert_eq!(
            r#"{"entity_id":"media_player.kitchen"}"#,
            serde_json::to_string(&member).unwrap()
        );

        let member = GroupMember {
            entity_id: "media_player.kitchen".into(),
            name: Some("x".repeat(65)),
            fixed: None,
        };
        assert!(member.validate().is_err());
    }

    #[test]
    fn number_device_class_and_display_mode_are_snake_case() {
        use crate::{NumberDeviceClass, NumberDisplayMode, NumberOptionField};

        assert_eq!("audio_level", NumberDeviceClass::AudioLevel.as_ref());
        assert_eq!(
            NumberDeviceClass::AudioLevel,
            NumberDeviceClass::from_str("audio_level").unwrap()
        );
        assert_eq!(
            serde_json::json!("audio_level"),
            serde_json::to_value(NumberDeviceClass::AudioLevel).unwrap()
        );
        assert_eq!("display_mode", NumberOptionField::DisplayMode.as_ref());
        assert_eq!("stepper", NumberDisplayMode::Stepper.as_ref());
        assert_eq!(NumberDisplayMode::Auto, NumberDisplayMode::default());
    }

    #[test]
    fn sensor_date_time_device_classes_are_snake_case() {
        use crate::SensorDeviceClass;

        for (name, class) in [
            ("date", SensorDeviceClass::Date),
            ("duration", SensorDeviceClass::Duration),
            ("timestamp", SensorDeviceClass::Timestamp),
        ] {
            assert_eq!(name, class.as_ref());
            assert_eq!(class, SensorDeviceClass::from_str(name).unwrap());
            assert_eq!(
                serde_json::json!(name),
                serde_json::to_value(class).unwrap()
            );
        }
    }

    #[test]
    fn webview_entity_type_is_webview() {
        use crate::EntityType;
        use strum::VariantNames;

        assert_eq!("webview", EntityType::Webview.as_ref());
        assert_eq!("webview", EntityType::Webview.to_string());
        assert_eq!(
            EntityType::Webview,
            EntityType::from_str("webview").unwrap()
        );
        assert_eq!(
            serde_json::json!("webview"),
            serde_json::to_value(EntityType::Webview).unwrap()
        );
        assert_eq!(
            EntityType::Webview,
            serde_json::from_value::<EntityType>(serde_json::json!("webview")).unwrap()
        );
        assert!(EntityType::VARIANTS.contains(&"webview"));
    }

    #[test]
    fn webview_enums_are_snake_case() {
        use crate::{
            WebviewAttribute, WebviewAuthType, WebviewCommand, WebviewFeature, WebviewOptionField,
        };
        use strum::VariantNames;

        assert!(WebviewFeature::VARIANTS.is_empty());

        for (name, cmd) in [
            ("open", WebviewCommand::Open),
            ("reload", WebviewCommand::Reload),
            ("clear_cache", WebviewCommand::ClearCache),
            ("clear_data", WebviewCommand::ClearData),
        ] {
            assert_eq!(name, cmd.as_ref());
            assert_eq!(cmd, WebviewCommand::from_str(name).unwrap());
            assert_eq!(serde_json::json!(name), serde_json::to_value(cmd).unwrap());
            assert_eq!(
                cmd,
                serde_json::from_value::<WebviewCommand>(serde_json::json!(name)).unwrap()
            );
        }
        assert_eq!(4, WebviewCommand::VARIANTS.len());

        assert_eq!(
            &[
                "url",
                "auth",
                "tls",
                "cookies",
                "user_agent",
                "zoom",
                "background_color",
                "show_navigation",
                "reload_interval",
                "buttons",
                "device_api"
            ],
            WebviewOptionField::VARIANTS
        );
        assert_eq!(
            serde_json::json!("device_api"),
            serde_json::to_value(WebviewOptionField::DeviceApi).unwrap()
        );
        assert_eq!(
            serde_json::json!("reload_interval"),
            serde_json::to_value(WebviewOptionField::ReloadInterval).unwrap()
        );

        assert_eq!(&["state"], WebviewAttribute::VARIANTS);

        assert_eq!(
            &["none", "basic", "bearer", "header"],
            WebviewAuthType::VARIANTS
        );
        assert_eq!(WebviewAuthType::None, WebviewAuthType::default());
        assert_eq!(
            WebviewAuthType::Bearer,
            serde_json::from_value::<WebviewAuthType>(serde_json::json!("bearer")).unwrap()
        );
    }

    #[test]
    fn webview_user_agent_round_trip() {
        use crate::WebviewUserAgent;

        for (name, user_agent) in [
            ("default", WebviewUserAgent::Default),
            ("mobile", WebviewUserAgent::Mobile),
            ("desktop", WebviewUserAgent::Desktop),
            (
                "MyDashboard/1.0",
                WebviewUserAgent::Other("MyDashboard/1.0".into()),
            ),
        ] {
            assert_eq!(name, user_agent.as_str());
            assert_eq!(user_agent, WebviewUserAgent::from(name));
            assert_eq!(
                serde_json::json!(name),
                serde_json::to_value(&user_agent).unwrap()
            );
            assert_eq!(
                user_agent,
                serde_json::from_value::<WebviewUserAgent>(serde_json::json!(name)).unwrap()
            );
        }
        assert_eq!(WebviewUserAgent::Default, WebviewUserAgent::default());
    }

    #[test]
    fn webview_options_round_trip() {
        use crate::WebviewEntityOptions;

        let examples = [
            // integration driver: bearer token
            serde_json::json!({
                "url": "https://dashboard.example.com/energy?kiosk=1",
                "auth": {
                    "type": "bearer",
                    "token": "eyJhbGciOiJIUzI1NiJ9.example.token"
                },
                "user_agent": "desktop",
                "zoom": 70
            }),
            // integration driver: API key header and cookie
            serde_json::json!({
                "url": "http://inverter.home.arpa/status",
                "auth": {
                    "type": "header",
                    "header_name": "X-API-Key",
                    "header_value": "3b1f0c9e7a"
                },
                "cookies": [
                    {
                        "name": "layout",
                        "value": "compact"
                    }
                ],
                "reload_interval": 60,
                "show_navigation": true
            }),
            // Core-API response: secret values replaced by the has_* flags
            serde_json::json!({
                "url": "https://nas.home.arpa:5001/status",
                "auth": {
                    "type": "basic",
                    "username": "viewer",
                    "has_password": true
                },
                "tls": {
                    "certificate_sha256": "3F:A9:12:5C:77:0B:E4:21:9D:6A:C8:0F:41:B2:93:EE:58:17:0C:D4:2A:9B:61:F0:7E:3C:88:15:A6:D2:4B:C9"
                },
                "cookies": [
                    {
                        "name": "layout",
                        "has_value": true
                    }
                ],
                "zoom": 80,
                "reload_interval": 300
            }),
            // all options
            serde_json::json!({
                "url": "https://dashboard.example.com/",
                "auth": {
                    "type": "none"
                },
                "tls": {
                    "allow_invalid_certificate": true
                },
                "cookies": [
                    {
                        "name": "session",
                        "value": "abc123",
                        "domain": "example.com",
                        "path": "/app",
                        "secure": true,
                        "http_only": true,
                        "expires": "2027-01-01T00:00:00Z"
                    }
                ],
                "user_agent": "MyDashboard/1.0",
                "zoom": 25,
                "background_color": "#1a2B3c",
                "show_navigation": false,
                "reload_interval": 86400,
                "buttons": {
                    "BACK": { "action": "function", "function": "back_or_close" },
                    "VOLUME_UP": { "action": "pass" },
                    "CHANNEL_UP": { "action": "key", "key": "ChannelUp" },
                    "RED": { "action": "key", "key": "ColorF0Red" }
                },
                "device_api": true
            }),
        ];

        for json in examples {
            let options: WebviewEntityOptions =
                serde_json::from_value(json.clone()).expect("Invalid web view options");
            assert!(
                options.validate().is_ok(),
                "Options should be valid: {:?}",
                options.validate()
            );
            assert_eq!(json, serde_json::to_value(&options).unwrap());
        }
    }

    #[test]
    fn webview_options_new_and_with_options() {
        use crate::intg::AvailableIntgEntity;
        use crate::{
            EntityType, WebviewAuth, WebviewAuthType, WebviewCookie, WebviewEntityOptions,
        };

        let mut options = WebviewEntityOptions::new("https://dashboard.example.com/energy");
        assert_eq!(
            serde_json::json!({ "url": "https://dashboard.example.com/energy" }),
            serde_json::to_value(&options).unwrap()
        );

        options.auth = Some(WebviewAuth {
            auth_type: WebviewAuthType::Bearer,
            token: Some("secret-token".into()),
            ..Default::default()
        });
        options.cookies = Some(vec![WebviewCookie::new("layout", "compact")]);
        options.zoom = Some(70);
        assert!(options.validate().is_ok());

        let entity: AvailableIntgEntity = serde_json::from_value(serde_json::json!({
            "entity_id": "dashboard-energy",
            "entity_type": "webview",
            "name": { "en": "Energy dashboard" }
        }))
        .unwrap();
        let entity = entity.with_options(&options).unwrap();
        assert_eq!(EntityType::Webview, entity.entity_type);
        assert_eq!(
            serde_json::json!({
                "url": "https://dashboard.example.com/energy",
                "auth": { "type": "bearer", "token": "secret-token" },
                "cookies": [{ "name": "layout", "value": "compact" }],
                "zoom": 70
            }),
            serde_json::Value::Object(entity.options.unwrap())
        );
    }

    #[test]
    fn webview_options_valid_edge_cases() {
        use crate::WebviewEntityOptions;

        for json in [
            serde_json::json!({ "url": "HTTPS://Example.com" }),
            serde_json::json!({ "url": "http://192.168.1.10:8123/lovelace/0" }),
            serde_json::json!({ "url": "https://example.com/", "zoom": 400 }),
            serde_json::json!({ "url": "https://example.com/", "reload_interval": 0 }),
            serde_json::json!({ "url": "https://example.com/", "reload_interval": 10 }),
            serde_json::json!({ "url": "https://example.com/", "background_color": "" }),
            serde_json::json!({ "url": "https://example.com/", "auth": { "type": "header", "header_name": "Authorization", "header_value": "Token abc" } }),
            serde_json::json!({ "url": "https://example.com/", "tls": { "certificate_sha256": "3fa9125c770be4219d6ac80f41b293ee58170cd42a9b61f07e3c8815a6d24bc9" } }),
            serde_json::json!({ "url": "https://example.com/", "cookies": [{ "name": "a", "value": "" }] }),
            serde_json::json!({ "url": "https://example.com/", "buttons": { "HOME": { "action": "key", "key": "BrowserHome" } } }),
            serde_json::json!({ "url": "https://example.com/", "buttons": { "HOME": { "action": "function", "function": "home" } } }),
            serde_json::json!({ "url": "https://example.com/", "buttons": { "HOME": { "action": "function", "function": "none" } } }),
            serde_json::json!({ "url": "https://example.com/", "buttons": { "BACK": { "action": "function", "function": "home" } } }),
        ] {
            let options: WebviewEntityOptions =
                serde_json::from_value(json.clone()).expect("Invalid web view options");
            assert!(
                options.validate().is_ok(),
                "{json} should be valid: {:?}",
                options.validate()
            );
        }
    }

    #[test]
    fn webview_options_validation_errors() {
        use crate::WebviewEntityOptions;

        let cookies: Vec<_> = (0..21)
            .map(|i| serde_json::json!({ "name": format!("c{i}"), "value": "v" }))
            .collect();

        for (json, field) in [
            (serde_json::json!({ "url": "file:///etc/passwd" }), "url"),
            (serde_json::json!({ "url": "javascript:alert(1)" }), "url"),
            (serde_json::json!({ "url": "http:/example.com/x" }), "url"),
            (serde_json::json!({ "url": "https://" }), "url"),
            (
                serde_json::json!({ "url": "https://user:secret@example.com/" }),
                "url",
            ),
            (
                serde_json::json!({ "url": format!("https://example.com/{}", "a".repeat(2030)) }),
                "url",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "zoom": 24 }),
                "zoom",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "zoom": 401 }),
                "zoom",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "reload_interval": 9 }),
                "reload_interval",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "reload_interval": 86401 }),
                "reload_interval",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "background_color": "red" }),
                "background_color",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "background_color": "#12345" }),
                "background_color",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "user_agent": "" }),
                "user_agent",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "user_agent": "a".repeat(257) }),
                "user_agent",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "tls": { "certificate_sha256": "3F:A9" } }),
                "tls",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "auth": { "type": "header", "header_name": "Cookie" } }),
                "auth",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "auth": { "type": "header", "header_name": "proxy-authorization" } }),
                "auth",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "auth": { "type": "header", "header_name": "Sec-Fetch-Mode" } }),
                "auth",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "auth": { "type": "header", "header_name": "X API Key" } }),
                "auth",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "auth": { "type": "basic", "username": "a".repeat(257) } }),
                "auth",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "auth": { "type": "basic", "password": "a".repeat(257) } }),
                "auth",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "auth": { "type": "bearer", "token": "a".repeat(4097) } }),
                "auth",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "auth": { "type": "header", "header_name": "X-Key", "header_value": "a".repeat(4097) } }),
                "auth",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "cookies": cookies }),
                "cookies",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "cookies": [{ "name": "", "value": "v" }] }),
                "cookies",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "cookies": [{ "name": "a", "value": "v".repeat(4097) }] }),
                "cookies",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "buttons": { "HOME": { "action": "pass" } } }),
                "buttons",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "buttons": { "home": { "action": "function", "function": "home" } } }),
                "buttons",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "buttons": { "POWER": { "action": "pass" } } }),
                "buttons",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "buttons": { "VOICE": { "action": "pass" } } }),
                "buttons",
            ),
            (
                serde_json::json!({ "url": "https://example.com/", "buttons": { "BACK": { "action": "pass" }, "back": { "action": "pass" } } }),
                "buttons",
            ),
        ] {
            let options: WebviewEntityOptions =
                serde_json::from_value(json.clone()).expect("Invalid web view options");
            let errors = options
                .validate()
                .expect_err(&format!("{json} should be invalid"));
            assert!(
                errors.errors().contains_key(field),
                "{json}: expected error for {field}, got: {errors:?}"
            );
        }
    }

    #[test]
    fn webview_button_names() {
        use crate::{
            WEBVIEW_FIXED_BUTTONS, WebviewButton, WebviewButtonFunction, WebviewButtonKey,
        };
        use strum::VariantNames;

        assert_eq!(
            &[
                "BACK",
                "DPAD_UP",
                "DPAD_DOWN",
                "DPAD_LEFT",
                "DPAD_RIGHT",
                "DPAD_MIDDLE",
                "VOLUME_UP",
                "VOLUME_DOWN",
                "CHANNEL_UP",
                "CHANNEL_DOWN",
                "MUTE",
                "PREV",
                "PLAY",
                "NEXT",
                "STOP",
                "RECORD",
                "MENU",
                "RED",
                "GREEN",
                "YELLOW",
                "BLUE",
                "HOME"
            ],
            WebviewButton::VARIANTS
        );
        assert_eq!(["POWER", "VOICE"], WEBVIEW_FIXED_BUTTONS);
        for button in WEBVIEW_FIXED_BUTTONS {
            assert!(WebviewButton::from_str(button).is_err(), "{button}");
        }
        assert_eq!(
            WebviewButton::Home,
            WebviewButton::from_str("HOME").unwrap()
        );
        assert_eq!(
            serde_json::json!("HOME"),
            serde_json::to_value(WebviewButton::Home).unwrap()
        );
        assert_eq!(
            WebviewButton::DpadMiddle,
            serde_json::from_value::<WebviewButton>(serde_json::json!("DPAD_MIDDLE")).unwrap()
        );

        assert_eq!(20, WebviewButtonFunction::VARIANTS.len());
        assert_eq!(
            serde_json::json!("back_or_close"),
            serde_json::to_value(WebviewButtonFunction::BackOrClose).unwrap()
        );
        assert_eq!(
            serde_json::json!("home"),
            serde_json::to_value(WebviewButtonFunction::Home).unwrap()
        );
        assert_eq!(
            WebviewButtonFunction::Home,
            WebviewButtonFunction::from_str("home").unwrap()
        );
        assert_eq!("none", WebviewButtonFunction::None.as_ref());

        // the UI Events key values, unchanged
        assert_eq!(37, WebviewButtonKey::VARIANTS.len());
        for (name, key) in [
            ("ArrowUp", WebviewButtonKey::ArrowUp),
            ("ContextMenu", WebviewButtonKey::ContextMenu),
            ("BrowserHome", WebviewButtonKey::BrowserHome),
            ("AudioVolumeMute", WebviewButtonKey::AudioVolumeMute),
            ("MediaTrackPrevious", WebviewButtonKey::MediaTrackPrevious),
            ("ColorF0Red", WebviewButtonKey::ColorF0Red),
            ("ColorF3Blue", WebviewButtonKey::ColorF3Blue),
        ] {
            assert_eq!(name, key.as_ref());
            assert_eq!(key, WebviewButtonKey::from_str(name).unwrap());
            assert_eq!(serde_json::json!(name), serde_json::to_value(key).unwrap());
        }
    }

    #[test]
    fn webview_button_action_round_trip() {
        use crate::{WebviewButtonAction, WebviewButtonFunction, WebviewButtonKey};

        for (json, action) in [
            (
                serde_json::json!({ "action": "pass" }),
                WebviewButtonAction::Pass,
            ),
            (
                serde_json::json!({ "action": "function", "function": "zoom_in" }),
                WebviewButtonAction::Function {
                    function: WebviewButtonFunction::ZoomIn,
                },
            ),
            (
                serde_json::json!({ "action": "function", "function": "none" }),
                WebviewButtonAction::Function {
                    function: WebviewButtonFunction::None,
                },
            ),
            (
                serde_json::json!({ "action": "key", "key": "ChannelUp" }),
                WebviewButtonAction::Key {
                    key: WebviewButtonKey::ChannelUp,
                },
            ),
            (
                serde_json::json!({ "action": "function", "function": "home" }),
                WebviewButtonAction::Function {
                    function: WebviewButtonFunction::Home,
                },
            ),
            (
                serde_json::json!({ "action": "key", "key": "BrowserHome" }),
                WebviewButtonAction::Key {
                    key: WebviewButtonKey::BrowserHome,
                },
            ),
        ] {
            assert_eq!(json, serde_json::to_value(action).unwrap());
            assert_eq!(
                action,
                serde_json::from_value::<WebviewButtonAction>(json).unwrap()
            );
        }
    }

    #[test]
    fn webview_button_action_rejects_invalid_objects() {
        use crate::WebviewButtonAction;

        for json in [
            serde_json::json!({}),
            serde_json::json!({ "action": "zoom" }),
            serde_json::json!({ "action": "PASS" }),
            serde_json::json!({ "action": "function" }),
            serde_json::json!({ "action": "function", "function": "zoom" }),
            serde_json::json!({ "action": "function", "function": "zoom_in", "key": "Enter" }),
            serde_json::json!({ "action": "key" }),
            serde_json::json!({ "action": "key", "key": "enter" }),
            serde_json::json!({ "action": "key", "key": "F1" }),
            serde_json::json!({ "action": "key", "key": "Enter", "function": "close" }),
            serde_json::json!({ "action": "pass", "key": "Enter" }),
            serde_json::json!({ "action": "pass", "function": "close" }),
            serde_json::json!({ "action": "pass", "repeat": true }),
            serde_json::json!("pass"),
        ] {
            let res = serde_json::from_value::<WebviewButtonAction>(json.clone());
            assert!(res.is_err(), "{json} must be refused: {res:?}");
        }
    }

    /// Every combination of the action with and without `function` and `key`: the error names
    /// the field which isn't allowed for the action, otherwise the missing field.
    #[test]
    fn webview_button_action_error_names_the_wrong_field() {
        use crate::WebviewButtonAction;

        const FUNCTION_NOT_ALLOWED: &str =
            "field `function` is only allowed for the function action";
        const KEY_NOT_ALLOWED: &str = "field `key` is only allowed for the key action";

        for (json, message) in [
            (
                serde_json::json!({ "action": "pass", "function": "close" }),
                FUNCTION_NOT_ALLOWED,
            ),
            (
                serde_json::json!({ "action": "pass", "key": "Enter" }),
                KEY_NOT_ALLOWED,
            ),
            (
                serde_json::json!({ "action": "pass", "function": "close", "key": "Enter" }),
                "fields `function` and `key` are not allowed for the pass action",
            ),
            (
                serde_json::json!({ "action": "function" }),
                "missing field `function`",
            ),
            (
                serde_json::json!({ "action": "function", "key": "Enter" }),
                KEY_NOT_ALLOWED,
            ),
            (
                serde_json::json!({ "action": "function", "function": "close", "key": "Enter" }),
                KEY_NOT_ALLOWED,
            ),
            (
                serde_json::json!({ "action": "key" }),
                "missing field `key`",
            ),
            (
                serde_json::json!({ "action": "key", "function": "close" }),
                FUNCTION_NOT_ALLOWED,
            ),
            (
                serde_json::json!({ "action": "key", "key": "Enter", "function": "close" }),
                FUNCTION_NOT_ALLOWED,
            ),
        ] {
            let err = serde_json::from_value::<WebviewButtonAction>(json.clone()).unwrap_err();
            assert_eq!(message, err.to_string(), "{json}");
        }

        // the valid combinations
        for json in [
            serde_json::json!({ "action": "pass" }),
            serde_json::json!({ "action": "function", "function": "close" }),
            serde_json::json!({ "action": "key", "key": "Enter" }),
        ] {
            let res = serde_json::from_value::<WebviewButtonAction>(json.clone());
            assert!(res.is_ok(), "{json}: {res:?}");
        }
    }

    #[test]
    fn webview_button_validation_error_names_the_button() {
        use crate::WebviewEntityOptions;

        for (button, message) in [
            ("HOME", "The pass action isn't allowed for button HOME"),
            ("POWER", "Button POWER has a fixed function in the web view"),
            ("SOURCE", "Unknown button SOURCE"),
        ] {
            let options: WebviewEntityOptions = serde_json::from_value(serde_json::json!({
                "url": "https://example.com/",
                "buttons": { button: { "action": "pass" } }
            }))
            .unwrap();
            let errors = options.validate().expect_err(button);
            let error = &errors.field_errors()["buttons"][0];
            assert_eq!("button", error.code);
            assert_eq!(Some(message), error.message.as_deref());
            assert_eq!(Some(&serde_json::json!(button)), error.params.get("button"));
        }
    }

    #[test]
    fn webview_device_api_option() {
        use crate::WebviewEntityOptions;

        let options = WebviewEntityOptions::new("https://example.com/");
        assert_eq!(None, options.device_api);

        for value in [true, false] {
            let json = serde_json::json!({ "url": "https://example.com/", "device_api": value });
            let options: WebviewEntityOptions = serde_json::from_value(json.clone()).unwrap();
            assert_eq!(Some(value), options.device_api);
            assert!(options.validate().is_ok());
            assert_eq!(json, serde_json::to_value(&options).unwrap());
        }

        for value in [serde_json::json!("true"), serde_json::json!(1)] {
            let res = serde_json::from_value::<WebviewEntityOptions>(
                serde_json::json!({ "url": "https://example.com/", "device_api": value }),
            );
            assert!(res.is_err(), "device_api {value} should fail: {res:?}");
        }
    }

    #[test]
    fn webview_auth_requires_type() {
        use crate::WebviewAuth;

        let res = serde_json::from_value::<WebviewAuth>(serde_json::json!({ "token": "abc" }));
        assert!(res.is_err(), "Missing auth type should fail: {res:?}");
    }

    #[test]
    fn webview_secret_validation_error_omits_the_secret() {
        use crate::{WebviewAuth, WebviewAuthType, WebviewCookie};

        let secret = "s".repeat(4097);
        let auth = WebviewAuth {
            auth_type: WebviewAuthType::Bearer,
            token: Some(secret.clone()),
            ..Default::default()
        };
        let errors = auth.validate().expect_err("Token should be too long");
        assert!(!format!("{errors:?}").contains(&secret));
        assert!(!errors.to_string().contains(&secret));
        assert!(errors.to_string().contains("token"), "{errors}");

        let cookie = WebviewCookie::new("session", secret.clone());
        let errors = cookie.validate().expect_err("Value should be too long");
        assert!(!format!("{errors:?}").contains(&secret));
        assert!(!errors.to_string().contains(&secret));
    }

    #[test]
    fn deserialize_mediaplayer_command_with_strum() {
        let cmd = MediaPlayerCommand::Digit_1;
        assert_eq!("digit_1", cmd.as_ref());
        assert_eq!(cmd, MediaPlayerCommand::from_str("digit_1").unwrap());
    }

    #[derive(Serialize, Deserialize)]
    struct FeatureTest {
        pub feature: MediaPlayerFeature,
    }

    #[test]
    fn deserialize_mediaplayer_feature() {
        let json = serde_json::json!({ "feature": "dpad" });
        let test: FeatureTest = serde_json::from_value(json).expect("Invalid json message");

        assert_eq!(MediaPlayerFeature::DPad, test.feature);
    }

    #[derive(Serialize, Deserialize)]
    struct CommandTest {
        pub cmd: MediaPlayerCommand,
    }

    #[test]
    fn deserialize_mediaplayer_command() {
        let json = serde_json::json!({ "cmd": "digit_0" });
        let test: CommandTest = serde_json::from_value(json).expect("Invalid json message");

        assert_eq!(MediaPlayerCommand::Digit_0, test.cmd);
    }

    #[test]
    fn deserialize_valid_audio_cfg() {
        let json =
            serde_json::json!({ "channels": 2, "sample_rate": 24000, "sample_format": "U16" });
        let cfg: AudioConfiguration = serde_json::from_value(json).expect("Invalid json message");

        assert_eq!(2, cfg.channels);
        assert_eq!(24000, cfg.sample_rate);
        assert_eq!(SampleFormat::U16, cfg.sample_format);

        assert!(
            cfg.validate().is_ok(),
            "Audio configuration should be valid"
        )
    }

    #[test]
    fn deserialize_audio_cfg_with_invalid_sample_format() {
        let json = serde_json::json!({ "sample_format": "I8" });
        let res = serde_json::from_value::<AudioConfiguration>(json);

        assert!(
            res.is_err(),
            "Invalid sample format should result in an error, but got: {res:?}"
        );
    }

    #[test]
    fn test_media_play_action() {
        use crate::MediaPlayAction;

        // Standard variants
        let action = MediaPlayAction::PlayNow;
        assert_eq!(action.as_str(), "PLAY_NOW");
        let serialized = serde_json::to_string(&action).unwrap();
        assert_eq!(serialized, "\"PLAY_NOW\"");
        let deserialized: MediaPlayAction = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, action);

        // Other variant
        let action = MediaPlayAction::Other("CUSTOM_ACTION".to_owned());
        assert_eq!(action.as_str(), "CUSTOM_ACTION");
        let serialized = serde_json::to_string(&action).unwrap();
        assert_eq!(serialized, "\"CUSTOM_ACTION\"");
        let deserialized: MediaPlayAction = serde_json::from_str(&serialized).unwrap();
        assert_eq!(deserialized, action);

        // From string
        assert_eq!(
            MediaPlayAction::from("PLAY_NEXT"),
            MediaPlayAction::PlayNext
        );
        assert_eq!(
            MediaPlayAction::from("SOME_UNKNOWN"),
            MediaPlayAction::Other("SOME_UNKNOWN".to_owned())
        );
    }

    #[test]
    fn browse_media_item_validates_media_id_length() {
        use crate::{BrowseMediaItem, MEDIA_ID_MAX_LENGTH};

        let item = |media_id: String| -> BrowseMediaItem {
            serde_json::from_value(serde_json::json!({ "media_id": media_id, "title": "foo" }))
                .unwrap()
        };
        // the limit is the number of characters, not bytes
        let max = "ü".repeat(MEDIA_ID_MAX_LENGTH as usize);

        assert!(item("".into()).validate().is_ok());
        assert!(item(max.clone()).validate().is_ok());
        assert!(item(max.clone() + "a").validate().is_err());

        // a single invalid child item invalidates the whole container
        let mut container = item("root".into());
        container.items = Some(vec![item("1".into()), item(max.clone())]);
        assert!(container.validate().is_ok());
        container.items = Some(vec![item("1".into()), item(max + "a")]);
        assert!(container.validate().is_err());
    }

    /// The errors as `field: code`, with the path of nested fields, sorted.
    fn error_codes(result: Result<(), validator::ValidationErrors>) -> Vec<String> {
        fn collect(errors: &validator::ValidationErrors, path: &str, codes: &mut Vec<String>) {
            use validator::ValidationErrorsKind;

            for (field, kind) in errors.errors() {
                match kind {
                    ValidationErrorsKind::Struct(errors) => {
                        collect(errors, &format!("{path}{field}."), codes)
                    }
                    ValidationErrorsKind::List(_) => panic!("no lists in video stream options"),
                    ValidationErrorsKind::Field(errors) => {
                        codes.extend(errors.iter().map(|e| format!("{path}{field}: {}", e.code)))
                    }
                }
            }
        }

        let mut codes = Vec::new();
        if let Err(errors) = result {
            collect(&errors, "", &mut codes);
        }
        codes.sort();
        codes
    }

    #[test]
    fn video_stream_entity_type_is_video_stream() {
        use crate::EntityType;
        use strum::VariantNames;

        assert_eq!("video_stream", EntityType::VideoStream.as_ref());
        assert_eq!("video_stream", EntityType::VideoStream.to_string());
        assert_eq!(
            EntityType::VideoStream,
            EntityType::from_str("video_stream").unwrap()
        );
        assert_eq!(
            serde_json::json!("video_stream"),
            serde_json::to_value(EntityType::VideoStream).unwrap()
        );
        assert_eq!(
            EntityType::VideoStream,
            serde_json::from_value::<EntityType>(serde_json::json!("video_stream")).unwrap()
        );
        assert!(EntityType::VARIANTS.contains(&"video_stream"));
    }

    #[test]
    fn video_stream_enums_are_snake_case() {
        use crate::{
            VideoStreamAttribute, VideoStreamAudio, VideoStreamAuthType, VideoStreamCommand,
            VideoStreamFeature, VideoStreamFit, VideoStreamOptionField, VideoStreamType,
        };
        use strum::VariantNames;

        assert!(VideoStreamFeature::VARIANTS.is_empty());
        assert_eq!(&["state"], VideoStreamAttribute::VARIANTS);
        assert_eq!(&["open", "close"], VideoStreamCommand::VARIANTS);
        assert_eq!(
            &[
                "url",
                "type",
                "snapshot_url",
                "snapshot_interval",
                "auth",
                "tls",
                "audio",
                "fit",
                "landscape",
                "keep_awake"
            ],
            VideoStreamOptionField::VARIANTS
        );
        assert_eq!(
            &["auto", "hls", "mjpeg", "snapshot"],
            VideoStreamType::VARIANTS
        );
        assert_eq!(VideoStreamType::Auto, VideoStreamType::default());
        assert_eq!(
            &["none", "basic", "bearer", "header", "url"],
            VideoStreamAuthType::VARIANTS
        );
        assert_eq!(VideoStreamAuthType::None, VideoStreamAuthType::default());
        assert_eq!(&["muted", "on", "off"], VideoStreamAudio::VARIANTS);
        assert_eq!(VideoStreamAudio::Muted, VideoStreamAudio::default());
        assert_eq!(&["contain", "cover"], VideoStreamFit::VARIANTS);
        assert_eq!(VideoStreamFit::Contain, VideoStreamFit::default());
    }

    #[test]
    fn video_stream_options_round_trip() {
        use crate::VideoStreamEntityOptions;

        let examples = [
            // integration driver with an address on demand and all defaults
            serde_json::json!({}),
            // integration driver: address on demand, still picture with a bearer token
            serde_json::json!({
                "snapshot_url": "http://192.168.1.5:8123/api/camera_proxy/camera.garage",
                "auth": { "type": "bearer", "token": "eyJhbGciOiJIUzI1NiJ9.example.token" }
            }),
            // Core-API response: secret value replaced by the has_* flag
            serde_json::json!({
                "url": "rtsp://192.168.1.20:554/sub",
                "auth": { "type": "basic", "username": "viewer", "has_password": true },
                "snapshot_url": "http://192.168.1.20/snapshot.jpg",
                "audio": "on"
            }),
            // all options
            serde_json::json!({
                "url": "rtsps://192.168.1.1:7441/{token}",
                "type": "auto",
                "snapshot_url": "https://192.168.1.1/snapshot?key={token}",
                "snapshot_interval": 60,
                "auth": { "type": "url", "token": "aBcDeF123456" },
                "tls": {
                    "certificate_sha256": "3F:A9:12:5C:77:0B:E4:21:9D:6A:C8:0F:41:B2:93:EE:58:17:0C:D4:2A:9B:61:F0:7E:3C:88:15:A6:D2:4B:C9",
                    "allow_invalid_certificate": false
                },
                "audio": "off",
                "fit": "cover",
                "landscape": true,
                "keep_awake": 0
            }),
        ];

        for json in examples {
            let options: VideoStreamEntityOptions =
                serde_json::from_value(json.clone()).expect("Invalid video stream options");
            assert_eq!(
                Vec::<String>::new(),
                error_codes(options.validate()),
                "{json}"
            );
            assert_eq!(json, serde_json::to_value(&options).unwrap());
        }
    }

    #[test]
    fn video_stream_options_valid_edge_cases() {
        use crate::VideoStreamEntityOptions;

        for json in [
            serde_json::json!({ "url": "rtsp://a" }),
            serde_json::json!({ "url": "RTSPS://Camera.home.arpa/Live" }),
            serde_json::json!({ "url": "HTTP://[::1]:8080/stream?a=b#c" }),
            serde_json::json!({ "url": format!("http://a/{}", "a".repeat(2039)) }),
            serde_json::json!({ "url": "rtsp://a/", "snapshot_url": "" }),
            serde_json::json!({ "url": "rtsp://a/", "snapshot_interval": 1 }),
            serde_json::json!({ "url": "rtsp://a/", "snapshot_interval": 3600 }),
            serde_json::json!({ "url": "rtsp://a/", "keep_awake": 3600 }),
            serde_json::json!({ "url": "rtsp://a/", "auth": { "type": "none" } }),
            // the server may accept an empty password
            serde_json::json!({ "url": "rtsp://a/", "auth": { "type": "basic", "username": "a" } }),
            serde_json::json!({ "url": "http://a/", "auth": { "type": "header", "header_name": "Authorization", "header_value": "Token abc" } }),
            // the header is only sent for the still picture, the address comes on demand
            serde_json::json!({ "snapshot_url": "http://a/", "auth": { "type": "header", "header_name": "X-Key", "header_value": "abc" } }),
            serde_json::json!({ "url": "rtsp://a/s?key={token}", "auth": { "type": "url", "token": "a%20b/c?d=e&f" } }),
            // one address with the placeholder is enough
            serde_json::json!({ "url": "rtsp://a/", "snapshot_url": "http://a/{token}", "auth": { "type": "url" } }),
            serde_json::json!({ "snapshot_url": "http://a/{token}", "auth": { "type": "url" } }),
            serde_json::json!({ "url": "rtsps://a/", "tls": {} }),
            serde_json::json!({ "url": "rtsps://a/", "tls": { "certificate_sha256": "3fa9125c770be4219d6ac80f41b293ee58170cd42a9b61f07e3c8815a6d24bc9" } }),
        ] {
            let options: VideoStreamEntityOptions =
                serde_json::from_value(json.clone()).expect("Invalid video stream options");
            assert_eq!(
                Vec::<String>::new(),
                error_codes(options.validate()),
                "{json}"
            );
        }
    }

    #[test]
    fn video_stream_options_validation_errors() {
        use crate::VideoStreamEntityOptions;

        for (json, errors) in [
            // URL scheme and form
            (
                serde_json::json!({ "url": "file:///etc/passwd" }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": "rtmp://a/live" }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": "rtsp:/a/live" }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": "rtsp:///live" }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": "https://" }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": "rtsp://a:port/" }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": "rtsp://a/\r\nX-Key: b" }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": " rtsp://a/live" }),
                vec!["url: invalid"],
            ),
            (serde_json::json!({ "url": "" }), vec!["url: length"]),
            (
                serde_json::json!({ "url": format!("http://a/{}", "a".repeat(2040)) }),
                vec!["url: length"],
            ),
            // user name or password in the URL
            (
                serde_json::json!({ "url": "rtsp://user:secret@a/live" }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://user@a/live" }),
                vec!["url: invalid"],
            ),
            // still picture
            (
                serde_json::json!({ "snapshot_url": "rtsp://a/live" }),
                vec!["snapshot_url: invalid"],
            ),
            (
                serde_json::json!({ "snapshot_url": "/snapshot.jpg" }),
                vec!["snapshot_url: invalid"],
            ),
            (
                serde_json::json!({ "snapshot_url": "http://user:secret@a/" }),
                vec!["snapshot_url: invalid"],
            ),
            (
                serde_json::json!({ "snapshot_interval": 0 }),
                vec!["snapshot_interval: range"],
            ),
            (
                serde_json::json!({ "snapshot_interval": 3601 }),
                vec!["snapshot_interval: range"],
            ),
            (
                serde_json::json!({ "keep_awake": 3601 }),
                vec!["keep_awake: range"],
            ),
            // basic without a user name
            (
                serde_json::json!({ "url": "rtsp://a/", "auth": { "type": "basic", "password": "b" } }),
                vec!["auth.username: required"],
            ),
            (
                serde_json::json!({ "url": "rtsp://a/", "auth": { "type": "basic", "username": "" } }),
                vec!["auth.username: required"],
            ),
            // request header with an RTSP address
            (
                serde_json::json!({ "url": "rtsp://a/", "auth": { "type": "bearer", "token": "b" } }),
                vec!["auth.type: invalid"],
            ),
            (
                serde_json::json!({ "url": "RTSPS://a/", "auth": { "type": "header", "header_name": "X-Key" } }),
                vec!["auth.type: invalid"],
            ),
            // token placeholder
            (
                serde_json::json!({ "url": "rtsp://a/", "auth": { "type": "url", "token": "b" } }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": "rtsp://a/#{token}", "auth": { "type": "url" } }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "snapshot_url": "http://a/", "auth": { "type": "url" } }),
                vec!["snapshot_url: invalid"],
            ),
            (
                serde_json::json!({ "auth": { "type": "url" } }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": "rtsp://{token}.a/", "auth": { "type": "url" } }),
                vec!["url: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "snapshot_url": "http://{token}/{token}", "auth": { "type": "url" } }),
                vec!["snapshot_url: invalid"],
            ),
            // characters and lengths of the credentials
            (
                serde_json::json!({ "url": "rtsp://a/{token}", "auth": { "type": "url", "token": "a b" } }),
                vec!["auth.token: invalid"],
            ),
            (
                serde_json::json!({ "url": "rtsp://a/{token}", "auth": { "type": "url", "token": "a#b" } }),
                vec!["auth.token: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "bearer", "token": "a\r\nX-Key: b" } }),
                vec!["auth.token: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "bearer", "token": " a" } }),
                vec!["auth.token: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "header", "header_name": "X-Key", "header_value": "ü" } }),
                vec!["auth.header_value: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "header", "header_name": "" } }),
                vec!["auth.header_name: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "header", "header_name": "X Key" } }),
                vec!["auth.header_name: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "header", "header_name": "Host" } }),
                vec!["auth.header_name: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "header", "header_name": "User-Agent" } }),
                vec!["auth.header_name: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "header", "header_name": "Sec-Fetch-Mode" } }),
                vec!["auth.header_name: invalid"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "header", "header_name": "a".repeat(65) } }),
                vec!["auth.header_name: length"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "basic", "username": "a".repeat(257), "password": "a".repeat(257) } }),
                vec!["auth.password: length", "auth.username: length"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "bearer", "token": "a".repeat(4097) } }),
                vec!["auth.token: length"],
            ),
            (
                serde_json::json!({ "url": "http://a/", "auth": { "type": "header", "header_name": "X-Key", "header_value": "a".repeat(4097) } }),
                vec!["auth.header_value: length"],
            ),
            // certificate
            (
                serde_json::json!({ "url": "rtsps://a/", "tls": { "certificate_sha256": "3F:A9" } }),
                vec!["tls.certificate_sha256: invalid"],
            ),
            // every error is reported
            (
                serde_json::json!({ "url": "rtsp://b:c@a/", "auth": { "type": "bearer", "token": "\n" }, "tls": { "certificate_sha256": "" }, "keep_awake": 9999 }),
                vec![
                    "auth.token: invalid",
                    "auth.type: invalid",
                    "keep_awake: range",
                    "tls.certificate_sha256: invalid",
                    "url: invalid",
                ],
            ),
        ] {
            let options: VideoStreamEntityOptions =
                serde_json::from_value(json.clone()).expect("Invalid video stream options");
            assert_eq!(errors, error_codes(options.validate()), "{json}");
        }
    }

    #[test]
    fn video_stream_range_errors_have_the_limits() {
        use crate::VideoStreamEntityOptions;

        let options = VideoStreamEntityOptions {
            snapshot_interval: Some(0),
            keep_awake: Some(3601),
            ..VideoStreamEntityOptions::new("rtsp://a/")
        };
        let errors = options.validate().unwrap_err();
        for (field, min) in [("snapshot_interval", 1), ("keep_awake", 0)] {
            let error = &errors.field_errors()[field][0];
            assert_eq!(serde_json::json!(min), error.params["min"], "{field}");
            assert_eq!(serde_json::json!(3600), error.params["max"], "{field}");
        }
    }

    #[test]
    fn video_stream_options_refuse_unknown_values() {
        use crate::{VideoStreamAuth, VideoStreamEntityOptions};

        for json in [
            serde_json::json!({ "type": "dash" }),
            serde_json::json!({ "audio": "loud" }),
            serde_json::json!({ "audio": true }),
            serde_json::json!({ "fit": "fill" }),
            serde_json::json!({ "landscape": 1 }),
            serde_json::json!({ "keep_awake": -1 }),
            serde_json::json!({ "auth": { "type": "digest" } }),
            serde_json::json!({ "auth": { "token": "abc" } }),
        ] {
            let res = serde_json::from_value::<VideoStreamEntityOptions>(json.clone());
            assert!(res.is_err(), "{json} should fail: {res:?}");
        }
        let res = serde_json::from_value::<VideoStreamAuth>(serde_json::json!({ "token": "abc" }));
        assert!(res.is_err(), "Missing auth type should fail: {res:?}");
    }

    #[test]
    fn video_stream_secrets_are_not_in_debug_output_and_errors() {
        use crate::VideoStreamEntityOptions;

        let options = |json: serde_json::Value| -> VideoStreamEntityOptions {
            serde_json::from_value(json).expect("Invalid video stream options")
        };
        let debug = format!(
            "{:?}",
            options(serde_json::json!({
                "url": "rtsp://user:S3cret@camera:7441/S3cret?key=S3cret",
                "snapshot_url": "http://camera/S3cret",
                "auth": {
                    "type": "basic",
                    "username": "viewer",
                    "password": "S3cret",
                    "token": "S3cret",
                    "header_value": "S3cret"
                }
            }))
        );
        assert!(!debug.contains("S3cret"), "{debug}");
        assert!(debug.contains("rtsp://camera:7441/***"), "{debug}");
        assert!(debug.contains("viewer"), "{debug}");
        assert_eq!(3, debug.matches("Some(\"***\")").count(), "{debug}");

        // invalid values: too long, or with characters which are not allowed
        for secret in ["S3cret\n".to_string(), "S3cret".repeat(700)] {
            for auth_type in ["basic", "bearer", "header", "url"] {
                let errors = options(serde_json::json!({
                    "url": format!("rtsp://user:{secret}@camera/{secret}"),
                    "snapshot_url": format!("ftp://camera/{secret}"),
                    "auth": {
                        "type": auth_type,
                        "password": secret,
                        "token": secret,
                        "header_value": secret
                    }
                }))
                .validate()
                .expect_err("invalid options");
                assert!(!format!("{errors:?}").contains("S3cret"), "{errors:?}");
                assert!(!errors.to_string().contains("S3cret"), "{errors}");
            }
        }
    }

    #[test]
    fn video_stream_user_options() {
        use crate::{VideoStreamAudio, VideoStreamFit, VideoStreamUserOptions};

        let json = serde_json::json!({
            "audio": "off", "fit": "cover", "landscape": true, "keep_awake": 3600
        });
        let user: VideoStreamUserOptions = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(Some(VideoStreamAudio::Off), user.audio);
        assert_eq!(Some(VideoStreamFit::Cover), user.fit);
        assert!(user.validate().is_ok());
        assert_eq!(json, serde_json::to_value(&user).unwrap());

        let user: VideoStreamUserOptions =
            serde_json::from_value(serde_json::json!({ "keep_awake": 3601 })).unwrap();
        assert_eq!(vec!["keep_awake: range"], error_codes(user.validate()));

        // every other option belongs to the integration driver
        for option in ["url", "type", "snapshot_url", "auth", "tls", "zoom"] {
            let res = serde_json::from_value::<VideoStreamUserOptions>(
                serde_json::json!({ option: null }),
            );
            assert!(res.is_err(), "{option} should fail: {res:?}");
        }
    }

    #[test]
    fn video_stream_open_params() {
        use crate::VideoStreamOpenParams;

        for (json, valid) in [
            (serde_json::json!({}), true),
            (serde_json::json!({ "duration": 4 }), false),
            (serde_json::json!({ "duration": 5 }), true),
            (serde_json::json!({ "duration": 3600 }), true),
            (serde_json::json!({ "duration": 3601 }), false),
        ] {
            let params: VideoStreamOpenParams = serde_json::from_value(json.clone()).unwrap();
            assert_eq!(valid, params.validate().is_ok(), "{json}");
            assert_eq!(json, serde_json::to_value(&params).unwrap());
        }
        for duration in [serde_json::json!("30"), serde_json::json!(-5)] {
            let res = serde_json::from_value::<VideoStreamOpenParams>(
                serde_json::json!({ "duration": duration }),
            );
            assert!(res.is_err(), "{duration} should fail: {res:?}");
        }
    }
}
