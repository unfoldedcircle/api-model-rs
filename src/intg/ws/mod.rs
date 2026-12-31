// Copyright (c) 2022 Unfolded Circle ApS and contributors
// SPDX-License-Identifier: Apache-2.0

//! Integration API specific WebSocket messages.

use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;
use std::collections::HashMap;
use std::fmt;
use strum_macros::*;
use url::Url;
use validator::{Validate, ValidationErrors};

use crate::entity::{errors_to_result, url_for_debug, video_stream_address_errors};
use crate::intg::{AvailableIntgEntity, DeviceState, IntegrationVersion};
use crate::model::{Oauth2Token, Pagination, Paging};
use crate::{
    BrowseMediaItem, EntityType, MEDIA_ID_MAX_LENGTH, MediaClass, MediaContentType,
    SearchMediaItem, VideoStreamAuth, VideoStreamTls, VideoStreamType,
};

/// Remote Two/3 initiated request messages for the integration driver.
///
/// The corresponding response message name is set with the strum message macro
///
/// # Examples
///
/// Deserialize from string:
/// ```
/// use std::str::FromStr;
/// use uc_api::intg::ws::R2Request;
/// assert_eq!(Ok(R2Request::SubscribeEvents), R2Request::from_str("subscribe_events"));
/// ```
// TODO refactor response message relationship? Use a typed DriverResponse variant as enum data.
//      --> verify Serde if data can be ignored while (de)serializing. This was the reason for using
//          the simple strum message approach...
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumMessage, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum R2Request {
    #[strum(message = "driver_version")]
    GetDriverVersion,
    // returns an event instead of a response message
    GetDeviceState,
    #[strum(message = "available_entities")]
    GetAvailableEntities,
    #[strum(message = "result")]
    SubscribeEvents,
    #[strum(message = "result")]
    UnsubscribeEvents,
    #[strum(message = "entity_states")]
    GetEntityStates,
    #[strum(message = "result")]
    EntityCommand,
    #[strum(message = "driver_metadata")]
    GetDriverMetadata,
    #[strum(message = "result")]
    SetupDriver,
    #[strum(message = "result")]
    SetDriverUserData,
    #[strum(message = "media_browse")]
    BrowseMedia,
    #[strum(message = "media_browse")]
    SearchMedia,
    #[strum(message = "video_stream_source")]
    GetVideoStreamSource,
}

/// Remote Two/3 response messages for the integration driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum R2Response {
    Version,
    SupportedEntityTypes,
    ConfiguredEntities,
    LocalizationCfg,
    RuntimeInfo,
    Oauth2AuthUrl,
    Oauth2Token,
}

/// Integration-specific events emitted from Remote Two/3
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum R2Event {
    Connect,
    Disconnect,
    EnterStandby,
    ExitStandby,
    AbortDriverSetup,
    Oauth2Authorization,
    Oauth2Refreshed,
}

/// Integration driver response messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum DriverResponse {
    Result,
    DriverVersion,
    AvailableEntities,
    EntityStates,
    DriverMetadata,
    MediaBrowse,
    MediaSearch,
    VideoStreamSource,
}

/// Events emitted from the integration driver
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum DriverEvent {
    AuthRequired,
    DeviceState,
    EntityChange,
    EntityAvailable,
    EntityRemoved,
    DriverSetupChange,
    AssistantEvent,
}

/// Request messages initiated from the Remote to the integration driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(AsRefStr, Display, EnumString, VariantNames)] // strum_macros
#[strum(serialize_all = "snake_case")]
pub enum DriverRequest {
    GetVersion,
    GetSupportedEntityTypes,
    GetConfiguredEntities,
    GetLocalizationCfg,
    GetRuntimeInfo,
    GenerateOauth2AuthUrl,
    CreateOauth2Cfg,
    GetOauth2Token,
    DeleteOauth2Token,
}

/// Payload data of a `driver_version` response message in `msg_data` property.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DriverVersionMsgData {
    /// Only required for multi-device integrations.
    pub name: Option<String>,
    pub version: Option<IntegrationVersion>,
}

/// Payload data of a `device_state` event message in `msg_data` property.  
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeviceStateMsgData {
    /// Only required for multi-device integrations.
    pub device_id: Option<String>,
    pub state: DeviceState,
}

/// Payload data of `entity_available` event message in `msg_data` property.
///
/// Optional event to notify the Remote that a new entity is available, or that the definition of
/// an available entity has changed, e.g. the value range of a number entity or a rotated token of a
/// web view entity. The payload is the complete entity definition, identical to an item of the
/// `available_entities` response.
///
/// Requires a Remote which supports the `webview` entity type. An older Remote ignores the event.
pub type EntityAvailableMsgData = AvailableIntgEntity;

/// Payload data of `entity_removed` event message in `msg_data` property.
///
/// Optional event to notify the Remote that an entity was removed and is no longer available. A
/// configured entity is not deleted, its state becomes `UNAVAILABLE`.
///
/// Requires a Remote which supports the `webview` entity type. An older Remote ignores the event.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EntityRemovedMsgData {
    /// Only required for multi-device integrations.
    pub device_id: Option<String>,
    pub entity_type: EntityType,
    pub entity_id: String,
}

#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AvailableEntitiesFilter {
    pub device_id: Option<String>,
    pub entity_type: Option<EntityType>,
}

/// Payload data of `available_entities` response message in `msg_data` property.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct AvailableEntitiesMsgData {
    pub filter: Option<AvailableEntitiesFilter>,
    #[validate(nested)]
    pub available_entities: Vec<AvailableIntgEntity>,
}

/// Payload data of `runtime_info` response message in `msg_data` property.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct RuntimeInfoMsgData {
    pub driver_id: String,
    pub intg_ids: Vec<String>,
    pub log_id: Option<String>,
}

/// Payload data of `generate_oauth2_auth_url` request message in `msg_data` property.
///
/// Request an OAuth2 authorization URL for the user.
///
/// A new unique authorization URL is created, which may only be used once. Only one active authorization URL per
/// integration is allowed. Old URLs will become invalid if multiple calls are made.
///
/// Once the user has authorized the integration driver by the authorization server, the `oauth2_authorization`
/// event is emitted.
///
/// The `client_data` dictionary can be used to encode driver-specific data into the URL, which will be returned
/// in the `oauth2_authorization` event. This allows linking the authorization event to internal driver states,
/// e.g., a setup flow step.
///
/// The following data fields are automatically injected by the core and overwritten if set by an integration:
/// - `intg`: set to the integration driver_id.
/// - `acc`: set to the default integration name.
/// - `dev`: set to the device address, used for the authentication callback URL.
///
/// ℹ️️ Implemented in firmware 2.2.3.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct GenerateOauth2AuthUrlMsgData {
    /// Additional key-value pairs which should be encoded into the `state` query parameter of the
    /// authorization request.
    pub client_data: HashMap<String, String>,
}

/// Payload data of `oauth2_auth_url` response message in `msg_data` property.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct Oauth2AuthUrlMsgData {
    pub auth_url: Url,
}

/// Payload data of `create_oauth2_cfg` request message in `msg_data` property.
///
/// Create an OAuth2 configuration entry in the Core.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct CreateOauth2CfgMsgData {
    /// Token identifier to use for the OAuth2 token
    #[validate(length(min = 1, max = 512, message = "Invalid length (min = 1, max = 512)"))]
    pub token_id: String,
    /// Friendly name of the OAuth2 token
    #[validate(length(min = 1, max = 50, message = "Invalid length (min = 1, max = 50)"))]
    pub name: String,
    /// The OAuth2 token as received in the oauth2_authorization event.
    pub token: Oauth2Token,
}

/// Payload data of `get_oauth2_token` request message in `msg_data` property.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct GetOauth2TokenMsgData {
    pub token_id: String,
    /// Force a token refresh, no matter if the current token is still valid or not.
    pub force_refresh: Option<bool>,
}

/// Payload data of `oauth2_token` response message in `msg_data` property.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct Oauth2TokenMsgData {
    pub token_id: String,
    pub token: Oauth2Token,
}

/// Payload data of `delete_oauth2_token` request message in `msg_data` property.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct DeleteOauth2TokenMsgData {
    pub token_id: String,
}

/// Payload data of `oauth2_authorization` event message in `msg_data` property.
///
/// Event that user has authorized the service.
///
/// This event is sent after the user has authorized the service. If the authorization was successful, the Core
/// retrieves the initial token for the integration to retrieve further information and setup the integration driver.
///
/// If authorization or token retrieval failed, the error field is set.
///
/// The returned token is not saved in the Core. An integration driver has to use `create_oauth2_cfg` to persist
/// an OAuth2 authorization for future use.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct Oauth2AuthorizationMsgData {
    /// Provided key-value pairs in the authorization request URL.
    pub client_data: HashMap<String, String>,
    /// Set if the authorization failed.
    pub error_code: Option<String>,
    pub error_description: Option<String>,
    /// Only set if authorization has been successful.
    pub token: Option<Oauth2Token>,
}

impl Oauth2AuthorizationMsgData {
    pub fn ok(client_data: HashMap<String, String>, token: Oauth2Token) -> Self {
        Self {
            client_data,
            error_code: None,
            error_description: None,
            token: Some(token),
        }
    }

    pub fn error<S: ToString, T: ToString>(
        client_data: HashMap<String, String>,
        code: S,
        description: Option<T>,
    ) -> Self {
        Self {
            client_data,
            error_code: Some(code.to_string()),
            error_description: description.map(|d| d.to_string()),
            token: None,
        }
    }
}

/// Payload data of `oauth2_refreshed` event message in `msg_data` property.
///
/// Event that the OAuth2 token has been refreshed.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct Oauth2RefreshedMsgData {
    /// Set if the authorization failed.
    pub error_code: Option<String>,
    pub error_description: Option<String>,
    /// Only set if authorization has been successful.
    pub token: Option<Oauth2Token>,
}

impl Oauth2RefreshedMsgData {
    pub fn ok(token: Oauth2Token) -> Self {
        Self {
            error_code: None,
            error_description: None,
            token: Some(token),
        }
    }

    pub fn error<S: ToString, T: ToString>(code: S, description: Option<T>) -> Self {
        Self {
            error_code: Some(code.to_string()),
            error_description: description.map(|d| d.to_string()),
            token: None,
        }
    }
}

/// Payload data of `browse_media` request message in `msg_data` property.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct BrowseMediaMsgData {
    /// media-player entity ID to browse.
    pub entity_id: String,
    /// Optional media content ID to restrict browsing.
    #[validate(length(max = MEDIA_ID_MAX_LENGTH, message = "Invalid length (max = 2048)"))]
    pub media_id: Option<String>,
    /// Optional media content type to restrict browsing.
    pub media_type: Option<MediaContentType>,
    /// Hint to the integration to return stable media IDs.
    pub stable_ids: Option<bool>,
    /// Optional paging object to limit returned items.
    #[validate(nested)]
    pub paging: Option<Paging>,
}

/// Payload data of `search_media` request message in `msg_data` property.
///
/// Search for media items in a media-player entity.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct SearchMediaMsgData {
    /// media-player entity ID to search in.
    pub entity_id: String,
    /// Free text search query.
    #[validate(length(min = 1, max = 255, message = "Invalid length (1..255)"))]
    pub query: String,
    /// Optional media content ID to limit the search scope. E.g., in a previously browsed media item.
    #[validate(length(max = MEDIA_ID_MAX_LENGTH, message = "Invalid length (max = 2048)"))]
    pub media_id: Option<String>,
    /// Optional media content type to limit the search scope. E.g., in a previously browsed media item.
    pub media_type: Option<MediaContentType>,
    /// Hint to the integration to return stable media IDs.
    pub stable_ids: Option<bool>,
    /// Additional user filter to limit the search scope.
    #[validate(nested)]
    pub filter: Option<SearchMediaFilter>,
    /// Optional paging object to limit returned items.
    #[validate(nested)]
    pub paging: Option<Paging>,
}

/// Filter for media search.
#[skip_serializing_none]
#[derive(Debug, Clone, Deserialize, Serialize, Validate)]
pub struct SearchMediaFilter {
    /// Optional list of media classes to filter the results.
    pub media_classes: Option<Vec<MediaClass>>,
    #[validate(length(max = 255, message = "Invalid length (max = 255)"))]
    pub artist: Option<String>,
    #[validate(length(max = 255, message = "Invalid length (max = 255)"))]
    pub album: Option<String>,
}

/// Media browse response in `msg_data` property.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct BrowseMediaResponseMsgData {
    /// Media browse result.
    #[validate(nested)]
    pub media: Option<BrowseMediaItem>,
    /// Pagination information for this result page.
    pub pagination: Pagination,
}

/// Media search response in `msg_data` property.
#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct SearchMediaResponseMsgData {
    /// Media search result.
    #[validate(nested)]
    pub media: Vec<SearchMediaItem>,
    /// Pagination information for this result page.
    pub pagination: Pagination,
}

/// Payload data of `get_video_stream_source` request message in `msg_data` property.
///
/// Sent by the Remote each time it connects to the stream of a video stream entity without a `url`
/// option: when the stream is opened, and when it connects again after an interruption. The driver
/// answers with [VideoStreamSourceMsgData], or with a `result` message with an error code if the
/// stream can't be started.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetVideoStreamSourceMsgData {
    /// video-stream entity ID.
    pub entity_id: String,
}

/// Payload data of `video_stream_source` response message in `msg_data` property.
///
/// Contains everything that is needed to connect to the stream: the `auth` and `tls` options of the
/// entity definition don't apply to it. The Remote never stores it.
///
/// The `Debug` output and the validation errors never contain a secret value, nor the path and
/// the query of the address, which can contain a token.
#[skip_serializing_none]
#[derive(Clone, Deserialize, Serialize)]
pub struct VideoStreamSourceMsgData {
    /// The entity ID of the request.
    pub entity_id: String,
    /// Address of the stream, with the rules of [VideoStreamEntityOptions::url](crate::VideoStreamEntityOptions::url).
    pub url: String,
    /// Type of an HTTP stream. Default: [VideoStreamType::Auto].
    #[serde(rename = "type")]
    pub stream_type: Option<VideoStreamType>,
    /// Credentials for the host of `url`.
    pub auth: Option<VideoStreamAuth>,
    /// Exception for an invalid TLS certificate of the host of `url`.
    pub tls: Option<VideoStreamTls>,
}

impl fmt::Debug for VideoStreamSourceMsgData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VideoStreamSourceMsgData")
            .field("entity_id", &self.entity_id)
            .field("url", &url_for_debug(&self.url))
            .field("stream_type", &self.stream_type)
            .field("auth", &self.auth)
            .field("tls", &self.tls)
            .finish()
    }
}

impl Validate for VideoStreamSourceMsgData {
    fn validate(&self) -> Result<(), ValidationErrors> {
        errors_to_result(video_stream_address_errors(
            Some(&self.url),
            None,
            self.auth.as_ref(),
            self.tls.as_ref(),
        ))
    }
}

#[skip_serializing_none]
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct GetMediaQueueMsgData {
    // TODO Media playback queue request in `msg_data` property.
    /// Optional paging object to limit returned items.
    #[validate(nested)]
    pub paging: Option<Paging>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{WebviewAuthType, WebviewEntityOptions, WebviewUserAgent};

    #[test]
    fn entity_available_msg_data_contains_the_entity_definition() {
        let json = serde_json::json!({
            "entity_id": "dashboard-energy",
            "entity_type": "webview",
            "name": {
                "en": "Energy dashboard",
                "de": "Energie-Dashboard"
            },
            "icon": "uc:web",
            "options": {
                "url": "https://dashboard.example.com/energy?kiosk=1",
                "auth": {
                    "type": "bearer",
                    "token": "eyJhbGciOiJIUzI1NiJ9.rotated.token"
                },
                "user_agent": "desktop",
                "zoom": 70
            },
            "attributes": {
                "state": "ON"
            }
        });

        let data: EntityAvailableMsgData =
            serde_json::from_value(json.clone()).expect("Invalid entity_available msg_data");
        assert!(data.validate().is_ok(), "{:?}", data.validate());
        assert_eq!(EntityType::Webview, data.entity_type);
        assert_eq!(json, serde_json::to_value(&data).unwrap());

        let options: WebviewEntityOptions =
            serde_json::from_value(serde_json::Value::Object(data.options.unwrap()))
                .expect("Invalid web view options");
        assert!(options.validate().is_ok());
        let auth = options.auth.expect("auth option");
        assert_eq!(WebviewAuthType::Bearer, auth.auth_type);
        assert_eq!(
            Some("eyJhbGciOiJIUzI1NiJ9.rotated.token"),
            auth.token.as_deref()
        );
        assert_eq!(Some(WebviewUserAgent::Desktop), options.user_agent);
    }

    #[test]
    fn entity_available_msg_data_without_options() {
        let json = serde_json::json!({
            "device_id": "dev1",
            "entity_type": "button",
            "entity_id": "button1",
            "features": ["press"],
            "name": { "en": "Button" },
            "area": "Living room"
        });

        let data: EntityAvailableMsgData =
            serde_json::from_value(json.clone()).expect("Invalid entity_available msg_data");
        assert_eq!(EntityType::Button, data.entity_type);
        assert!(data.options.is_none());
        assert_eq!(json, serde_json::to_value(&data).unwrap());
    }

    #[test]
    fn entity_removed_msg_data_with_webview() {
        let json = serde_json::json!({
            "entity_type": "webview",
            "entity_id": "dashboard-energy"
        });

        let data: EntityRemovedMsgData =
            serde_json::from_value(json.clone()).expect("Invalid entity_removed msg_data");
        assert_eq!(EntityType::Webview, data.entity_type);
        assert_eq!("dashboard-energy", data.entity_id);
        assert_eq!(json, serde_json::to_value(&data).unwrap());
    }

    #[test]
    fn browse_and_search_requests_validate_media_id_length() {
        for (length, valid) in [
            (MEDIA_ID_MAX_LENGTH, true),
            (MEDIA_ID_MAX_LENGTH + 1, false),
        ] {
            let media_id = "a".repeat(length as usize);

            let browse: BrowseMediaMsgData = serde_json::from_value(serde_json::json!({
                "entity_id": "media-1",
                "media_id": media_id
            }))
            .unwrap();
            assert_eq!(valid, browse.validate().is_ok(), "browse: {length}");

            let search: SearchMediaMsgData = serde_json::from_value(serde_json::json!({
                "entity_id": "media-1",
                "query": "foo",
                "media_id": media_id
            }))
            .unwrap();
            assert_eq!(valid, search.validate().is_ok(), "search: {length}");
        }
    }

    #[test]
    fn video_stream_source_messages() {
        use std::str::FromStr;
        use strum::EnumMessage;

        let request = R2Request::from_str("get_video_stream_source").unwrap();
        assert_eq!(R2Request::GetVideoStreamSource, request);
        assert_eq!(
            Ok(DriverResponse::VideoStreamSource),
            DriverResponse::from_str(request.get_message().unwrap())
        );

        let json = serde_json::json!({ "entity_id": "camera-garage" });
        let data: GetVideoStreamSourceMsgData = serde_json::from_value(json.clone()).unwrap();
        assert_eq!("camera-garage", data.entity_id);
        assert_eq!(json, serde_json::to_value(&data).unwrap());

        for json in [
            serde_json::json!({
                "entity_id": "camera-garage",
                "url": "http://192.168.1.5:8123/api/hls/9f2c7e/master_playlist.m3u8",
                "type": "hls"
            }),
            serde_json::json!({
                "entity_id": "camera-garage",
                "url": "rtsps://192.168.1.1:7441/{token}",
                "auth": { "type": "url", "token": "aBcDeF123456" },
                "tls": { "allow_invalid_certificate": true }
            }),
        ] {
            let data: VideoStreamSourceMsgData = serde_json::from_value(json.clone()).unwrap();
            assert!(data.validate().is_ok(), "{:?}", data.validate());
            assert_eq!(json, serde_json::to_value(&data).unwrap());
        }
        let res = serde_json::from_value::<VideoStreamSourceMsgData>(
            serde_json::json!({ "entity_id": "camera-garage" }),
        );
        assert!(res.is_err(), "url is required: {res:?}");
    }

    #[test]
    fn video_stream_source_is_checked_like_the_options() {
        for json in [
            serde_json::json!({ "url": "file:///etc/passwd" }),
            serde_json::json!({ "url": "" }),
            serde_json::json!({ "url": "rtsp://user:S3cret@camera/" }),
            serde_json::json!({ "url": "rtsp://camera/S3cret", "auth": { "type": "bearer", "token": "S3cret" } }),
            serde_json::json!({ "url": "rtsp://camera/S3cret", "auth": { "type": "basic", "password": "S3cret" } }),
            serde_json::json!({ "url": "rtsp://camera/S3cret", "auth": { "type": "url", "token": "S3cret" } }),
            serde_json::json!({ "url": "rtsps://camera/S3cret", "tls": { "certificate_sha256": "3F" } }),
        ] {
            let mut msg_data = json.clone();
            msg_data["entity_id"] = "camera".into();
            let data: VideoStreamSourceMsgData = serde_json::from_value(msg_data).unwrap();
            let errors = data.validate().expect_err(&format!("{json}"));

            for output in [
                format!("{data:?}"),
                format!("{errors:?}"),
                errors.to_string(),
            ] {
                assert!(!output.contains("S3cret"), "{output}");
            }
        }
    }
}
