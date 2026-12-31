use super::*;
use crate::*;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateRoleParams {
	pub name: String,
	pub permissions: permissions::GlobalPermissions,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UpdateRoleParams {
	pub role_id: uuid::Uuid,
	pub name: String,
	pub permissions: permissions::GlobalPermissions,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DeleteRoleParams {
	pub role_id: uuid::Uuid,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Role {
	pub id: uuid::Uuid,
	pub name: String,
	pub permissions: permissions::GlobalPermissions,
}

pub async fn create_role(app: wspc::App, socket: wspc::Socket, params: wspc::Params<CreateRoleParams>) -> error::Result<Role> {
	let state = app.get_state::<app::AppState>().unwrap();
	let permissions = auth::get_global_permissions(&state, &socket).await?;

	if !permissions.contains(permissions::GlobalPermissions::MANAGE_ROLES | params.permissions) {
		return Err(error::Error::Unauthorized);
	}

	let role = db::create_role(&state.db_pool, &params.name, params.permissions).await?;

	Ok(role.into())
}

pub async fn update_role(app: wspc::App, socket: wspc::Socket, params: wspc::Params<UpdateRoleParams>) -> error::Result<role::Role> {
	let state = app.get_state::<app::AppState>().unwrap();
	let permissions = auth::get_global_permissions(&state, &socket).await?;

	if !permissions.contains(permissions::GlobalPermissions::MANAGE_ROLES | params.permissions) {
		return Err(error::Error::Unauthorized);
	}

	let role = db::get_role(&state.db_pool, params.role_id).await?;

	if !permissions.contains(role.permissions) {
		return Err(error::Error::Unauthorized);
	}

	let role = db::update_role(&state.db_pool, params.role_id, &params.name, params.permissions).await?;

	Ok(role.into())
}

pub async fn delete_role(app: wspc::App, socket: wspc::Socket, params: wspc::Params<DeleteRoleParams>) -> error::Result<Role> {
	let state = app.get_state::<app::AppState>().unwrap();
	let permissions = auth::get_global_permissions(&state, &socket).await?;

	if !permissions.contains(permissions::GlobalPermissions::MANAGE_ROLES) {
		return Err(error::Error::Unauthorized);
	}

	let mut tx = state.db_pool.begin().await?;

	let role = db::delete_role(&mut *tx, params.role_id).await?;

	if !permissions.contains(role.permissions) {
		return Err(error::Error::Unauthorized);
	}

	tx.commit().await?;

	Ok(role.into())
}

pub async fn list_roles(app: wspc::App) -> error::Result<Vec<role::Role>> {
	let state = app.get_state::<app::AppState>().unwrap();

	let roles = db::get_roles(&state.db_pool).await?;

	Ok(roles.into_iter().map(Into::into).collect())
}

impl From<db::Role> for Role {
	#[inline(always)]
	fn from(role: db::Role) -> Self {
		Self {
			id: role.id,
			name: role.name,
			permissions: role.permissions,
		}
	}
}
