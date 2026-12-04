use super::*;
use crate::*;

#[derive(Debug, Clone, serde::Deserialize)]
pub struct CreateProfileRoleParams {
	pub public_key: crypto::PublicKey,
	pub role_id: uuid::Uuid,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct DeleteProfileRoleParams {
	pub profile_role_id: uuid::Uuid,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ListProfileRolesParams {
	pub public_key: crypto::PublicKey,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ProfileRole {
	pub id: uuid::Uuid,
	pub profile: profile::Profile,
	pub role: role::Role,
}

pub async fn create_profile_role(app: wspc::App, socket: wspc::Socket, params: wspc::Params<CreateProfileRoleParams>) -> error::Result<ProfileRole> {
	let state = app.get_state::<app::AppState>().unwrap();
	let permissions = auth::get_global_permissions(&state, &socket).await?;

	if !permissions.contains(permissions::GlobalPermissions::MANAGE_ROLES) {
		return Err(error::Error::Unauthorized);
	}

	let Some(profile) = db::get_profile_by_public_key(&state.db_pool, params.public_key).await? else {
		return Err(error::Error::ProfileDoesNotExist);
	};

	let role = db::get_role(&state.db_pool, params.role_id).await?;

	if !permissions.contains(role.permissions) {
		return Err(error::Error::Unauthorized);
	}

	let profile_role = db::insert_profile_role(&state.db_pool, profile.id, role.id).await?;
	let role = db::get_role(&state.db_pool, profile_role.role_id).await?;

	Ok((profile_role, role, profile).into())
}

pub async fn delete_profile_role(app: wspc::App, socket: wspc::Socket, params: wspc::Params<DeleteProfileRoleParams>) -> error::Result<ProfileRole> {
	let state = app.get_state::<app::AppState>().unwrap();
	let permissions = auth::get_global_permissions(&state, &socket).await?;

	if !permissions.contains(permissions::GlobalPermissions::MANAGE_ROLES) {
		return Err(error::Error::Unauthorized);
	}

	let profile_role = db::delete_profile_role(&state.db_pool, params.profile_role_id).await?;
	let profile = db::get_profile(&state.db_pool, profile_role.profile_id).await?;
	let role = db::get_role(&state.db_pool, profile_role.role_id).await?;

	Ok((profile_role, role, profile).into())
}

pub async fn list_profile_roles(app: wspc::App, socket: wspc::Socket, params: wspc::Params<ListProfileRolesParams>) -> error::Result<Vec<ProfileRole>> {
	let state = app.get_state::<app::AppState>().unwrap();

	if !auth::is_auth(&socket) {
		return Err(error::Error::Unauthorized);
	}

	let Some(profile) = db::get_profile_by_public_key(&state.db_pool, params.public_key).await? else {
		return Err(error::Error::ProfileDoesNotExist);
	};

	let profile_roles = db::get_profile_roles(&state.db_pool, profile.id).await?;

	let mut result = Vec::new();

	for profile_role in profile_roles {
		let role = db::get_role(&state.db_pool, profile_role.role_id).await?;

		result.push((profile_role, role, profile.clone()).into());
	}

	Ok(result)
}

impl From<(db::ProfileRole, db::Role, db::Profile)> for ProfileRole {
	#[inline(always)]
	fn from((profile_role, role, profile): (db::ProfileRole, db::Role, db::Profile)) -> Self {
		let id = profile_role.id;
		let role = role.into();
		let profile = profile.into();

		Self { id, role, profile }
	}
}
