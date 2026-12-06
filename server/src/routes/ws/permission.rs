use super::*;
use crate::*;

#[derive(Debug, Clone, serde::Deserialize)]
pub struct GetChannelPermissionsParams {
	pub channel_id: uuid::Uuid,
}

pub async fn get_global_permissions(app: wspc::App, socket: wspc::Socket) -> error::Result<permissions::GlobalPermissions> {
	let state = app.get_state::<app::AppState>().unwrap();

	let Some(authenticated) = socket.get_state::<auth::AuthenticatedPayload>() else {
		return Err(error::Error::Unauthorized);
	};

	permissions::get_global_permissions(&state, authenticated.public_key).await
}

pub async fn get_channel_permissions(app: wspc::App, socket: wspc::Socket, params: wspc::Params<GetChannelPermissionsParams>) -> error::Result<permissions::ChannelPermissions> {
	let state = app.get_state::<app::AppState>().unwrap();

	let Some(authenticated) = socket.get_state::<auth::AuthenticatedPayload>() else {
		return Err(error::Error::Unauthorized);
	};

	permissions::get_channel_permissions(&state, authenticated.public_key, params.channel_id).await
}
