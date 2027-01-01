use super::*;
use crate::*;

use uuid::Uuid;

use std::fmt;
use std::ops;

#[derive(Debug, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub enum ChannelType {
	Text,
	Voice,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Channel {
	pub id: Uuid,
	pub name: String,
	#[serde(rename = "type")]
	pub r#type: ChannelType,
	pub permissions: permissions::ChannelPermissions,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct CreateChannelParams {
	pub name: String,
	pub r#type: ChannelType,
	pub permissions: permissions::ChannelPermissions,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct UpdateChannelParams {
	pub channel_id: uuid::Uuid,
	pub name: String,
	pub r#type: ChannelType,
	pub permissions: permissions::ChannelPermissions,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct DeleteChannelParams {
	pub channel_id: uuid::Uuid,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct JoinChannelParams {
	pub channel_id: ChannelIdentifier,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ChannelMember {
	pub profile: profile::Profile,
	pub socket_id: Uuid,
}

#[derive(Debug, serde::Serialize)]
pub struct JoinChannelResponse {
	pub channel: Channel,
	pub members: Vec<ChannelMember>,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
pub struct ChannelIdentifier(pub Uuid);

pub async fn create_channel(app: wspc::App, socket: wspc::Socket, params: wspc::Params<CreateChannelParams>) -> error::Result<Channel> {
	let state = app.get_state::<app::AppState>().unwrap();
	let permissions = auth::get_global_permissions(&state, &socket).await?;

	if !permissions.contains(permissions::GlobalPermissions::MANAGE_CHANNELS) {
		return Err(error::Error::Unauthorized);
	}

	let channel_type = params.r#type.into();
	let channel: Channel = db::create_channel(&state.db_pool, &params.name, channel_type, params.permissions).await?.into();

	app.room("global").emit("channelCreated", (&channel,))?;

	Ok(channel)
}

pub async fn update_channel(app: wspc::App, socket: wspc::Socket, params: wspc::Params<UpdateChannelParams>) -> error::Result<Channel> {
	let state = app.get_state::<app::AppState>().unwrap();
	let permissions = auth::get_global_permissions(&state, &socket).await?;

	if !permissions.contains(permissions::GlobalPermissions::MANAGE_CHANNELS) {
		return Err(error::Error::Unauthorized);
	}

	let channel_type = params.r#type.into();
	let channel: Channel = db::update_channel(&state.db_pool, params.channel_id, &params.name, channel_type, params.permissions).await?.into();

	app.room("global").emit("channelUpdated", (&channel,))?;

	Ok(channel)
}

pub async fn delete_channel(app: wspc::App, socket: wspc::Socket, params: wspc::Params<DeleteChannelParams>) -> error::Result<Channel> {
	let state = app.get_state::<app::AppState>().unwrap();
	let permissions = auth::get_global_permissions(&state, &socket).await?;

	if !permissions.contains(permissions::GlobalPermissions::MANAGE_CHANNELS) {
		return Err(error::Error::Unauthorized);
	}

	let channel: Channel = db::delete_channel(&state.db_pool, params.channel_id).await?.into();

	app.room("global").emit("channelDeleted", (&channel,))?;

	Ok(channel)
}

pub async fn list_channels(app: wspc::App, socket: wspc::Socket) -> error::Result<Vec<Channel>> {
	let state = app.get_state::<app::AppState>().unwrap();

	let mut channels = Vec::<Channel>::new();
	let all_channels = db::get_channels(&state.db_pool).await?;

	for channel in all_channels {
		let permissions = auth::get_channel_permissions(&state, &socket, channel.id).await?;

		if permissions.contains(permissions::ChannelPermissions::READ_MESSAGES) {
			channels.push(channel.into());
		}
	}

	Ok(channels)
}

pub async fn join_channel(app: wspc::App, socket: wspc::Socket, params: wspc::Params<JoinChannelParams>) -> error::Result<JoinChannelResponse> {
	let state = app.get_state::<app::AppState>().unwrap();

	let Some(auth) = socket.get_state::<auth::AuthenticatedPayload>() else {
		return Err(error::Error::Unauthorized);
	};

	let permissions = auth::get_channel_permissions(&state, &socket, *params.channel_id).await?;

	if !permissions.contains(permissions::ChannelPermissions::READ_MESSAGES) {
		return Err(error::Error::Unauthorized);
	}

	let Some(profile) = db::get_profile_by_public_key(&state.db_pool, auth.public_key).await? else {
		return Err(error::Error::ProfileDoesNotExist);
	};

	let channel: Channel = db::get_channel(&state.db_pool, *params.channel_id).await?.into();
	let room = app.room(params.channel_id);

	let member = ChannelMember {
		profile: profile.into(),
		socket_id: socket.id(),
	};

	if let Some(channel) = socket.get_state::<ChannelIdentifier>() {
		let room = app.room(channel);
		let member = member.clone();

		socket.leave(channel).await?;
		room.emit("channelMemberLeft", (member,))?;
	};

	room.emit("channelMemberJoined", (member,))?;

	socket.join(params.channel_id).await?;
	socket.set_state(params.channel_id);

	let sockets = room.sockets();
	let mut members = Vec::new();

	for socket in sockets {
		let Some(auth) = socket.get_state::<auth::AuthenticatedPayload>() else { continue };
		let Some(profile) = db::get_profile_by_public_key(&state.db_pool, auth.public_key).await? else {
			continue;
		};

		members.push(ChannelMember {
			profile: profile.into(),
			socket_id: socket.id(),
		});
	}

	Ok(JoinChannelResponse { channel, members })
}

impl fmt::Display for ChannelIdentifier {
	#[inline]
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		self.0.fmt(f)
	}
}

impl ops::Deref for ChannelIdentifier {
	type Target = Uuid;
	#[inline(always)]
	fn deref(&self) -> &Self::Target {
		&self.0
	}
}

impl From<db::Channel> for Channel {
	#[inline(always)]
	fn from(value: db::Channel) -> Self {
		Self {
			id: value.id,
			name: value.name,
			r#type: value.r#type.into(),
			permissions: value.permissions,
		}
	}
}

impl From<db::ChannelType> for ChannelType {
	#[inline(always)]
	fn from(value: db::ChannelType) -> Self {
		match value {
			db::ChannelType::Text => Self::Text,
			db::ChannelType::Voice => Self::Voice,
		}
	}
}

impl From<ChannelType> for db::ChannelType {
	#[inline(always)]
	fn from(value: ChannelType) -> Self {
		match value {
			ChannelType::Text => Self::Text,
			ChannelType::Voice => Self::Voice,
		}
	}
}
