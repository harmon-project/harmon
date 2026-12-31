use crate::*;

use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Role {
	pub id: Uuid,
	pub name: String,
	pub permissions: permissions::GlobalPermissions,
	pub created_at: time::OffsetDateTime,
	pub updated_at: time::OffsetDateTime,
}

pub async fn get_role(pool: impl sqlx::SqliteExecutor<'_>, role_id: Uuid) -> error::Result<Role> {
	Ok(sqlx::query_as!(
		Role,
		r#"
			SELECT
				id as "id!: Uuid",
				name,
				permissions as "permissions!: permissions::GlobalPermissions",
				created_at as "created_at!: time::OffsetDateTime",
				updated_at as "updated_at!: time::OffsetDateTime"
			FROM
				roles
			WHERE
				id = $1
		"#,
		role_id
	)
	.fetch_one(pool)
	.await?)
}

pub async fn create_role(pool: impl sqlx::SqliteExecutor<'_>, name: &str, permissions: permissions::GlobalPermissions) -> error::Result<Role> {
	let id = Uuid::now_v7();
	let created_at = time::OffsetDateTime::now_utc();

	Ok(sqlx::query_as!(
		Role,
		r#"
            INSERT INTO roles
                (id, name, permissions, created_at, updated_at)
            VALUES
                ($1, $2, $3, $4, $4)
            RETURNING
                id as "id!: Uuid",
                name,
                permissions as "permissions!: permissions::GlobalPermissions",
                created_at as "created_at!: time::OffsetDateTime",
                updated_at as "updated_at!: time::OffsetDateTime"
        "#,
		id,
		name,
		permissions,
		created_at
	)
	.fetch_one(pool)
	.await?)
}

pub async fn update_role(pool: impl sqlx::SqliteExecutor<'_>, role_id: Uuid, name: &str, permissions: permissions::GlobalPermissions) -> error::Result<Role> {
	let updated_at = time::OffsetDateTime::now_utc();

	Ok(sqlx::query_as!(
		Role,
		r#"
			UPDATE
				roles
			SET
				name = $2,
				permissions = $3,
				updated_at = $4
			WHERE
				id = $1
			RETURNING
				id as "id!: Uuid",
				name,
				permissions as "permissions!: permissions::GlobalPermissions",
				created_at as "created_at!: time::OffsetDateTime",
				updated_at as "updated_at!: time::OffsetDateTime"
		"#,
		role_id,
		name,
		permissions,
		updated_at
	)
	.fetch_one(pool)
	.await?)
}

pub async fn delete_role(pool: impl sqlx::SqliteExecutor<'_>, role_id: Uuid) -> error::Result<Role> {
	Ok(sqlx::query_as!(
		Role,
		r#"
			DELETE FROM
				roles
			WHERE
				id = $1
			RETURNING
				id as "id!: Uuid",
				name,
				permissions as "permissions!: permissions::GlobalPermissions",
				created_at as "created_at!: time::OffsetDateTime",
				updated_at as "updated_at!: time::OffsetDateTime"
		"#,
		role_id
	)
	.fetch_one(pool)
	.await?)
}

pub async fn get_roles_from_profile(pool: impl sqlx::SqliteExecutor<'_>, profile_id: Uuid) -> error::Result<Vec<Role>> {
	Ok(sqlx::query_as!(
		Role,
		r#"
			SELECT
				roles.id as "id!: Uuid",
				roles.name,
				roles.permissions as "permissions!: permissions::GlobalPermissions",
				roles.created_at as "created_at!: time::OffsetDateTime",
				roles.updated_at as "updated_at!: time::OffsetDateTime"
			FROM
				roles
			INNER JOIN
				profile_roles ON profile_roles.role_id = roles.id
			WHERE
				profile_roles.profile_id = $1
		"#,
		profile_id,
	)
	.fetch_all(pool)
	.await?)
}

pub async fn get_roles(pool: impl sqlx::SqliteExecutor<'_>) -> error::Result<Vec<Role>> {
	Ok(sqlx::query_as!(
		Role,
		r#"
			SELECT
				id as "id!: Uuid",
				name,
				permissions as "permissions!: permissions::GlobalPermissions",
				created_at as "created_at!: time::OffsetDateTime",
				updated_at as "updated_at!: time::OffsetDateTime"
			FROM
				roles
		"#
	)
	.fetch_all(pool)
	.await?)
}
