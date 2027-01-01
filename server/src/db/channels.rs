use crate::*;

use uuid::Uuid;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
pub enum ChannelType {
	Text = 0,
	Voice = 1,
}

#[derive(Debug, Clone)]
pub struct Channel {
	pub id: Uuid,
	pub name: String,
	pub r#type: ChannelType,
	pub permissions: permissions::ChannelPermissions,
	pub created_at: time::OffsetDateTime,
}

pub async fn create_channel(pool: impl sqlx::SqliteExecutor<'_>, name: &str, r#type: ChannelType, permissions: permissions::ChannelPermissions) -> error::Result<Channel> {
	let id = Uuid::now_v7();
	let created_at = time::OffsetDateTime::now_utc();

	Ok(sqlx::query_as!(
		Channel,
		r#"
			INSERT INTO channels
				(id, name, type, permissions, created_at)
			VALUES
				(?, ?, ?, ?, ?)
			RETURNING
				id as "id!: Uuid",
				name,
				type as "type: ChannelType",
				permissions as "permissions!: permissions::ChannelPermissions",
				created_at as "created_at!: time::OffsetDateTime"
		"#,
		id,
		name,
		r#type,
		permissions,
		created_at
	)
	.fetch_one(pool)
	.await?)
}

pub async fn update_channel(pool: impl sqlx::SqliteExecutor<'_>, channel_id: Uuid, name: &str, r#type: ChannelType, permissions: permissions::ChannelPermissions) -> error::Result<Channel> {
	Ok(sqlx::query_as!(
		Channel,
		r#"
			UPDATE
				channels
			SET
				name = ?,
				type = ?,
				permissions = ?
			WHERE
				id = ?
			RETURNING
				id as "id!: Uuid",
				name,
				type as "type: ChannelType",
				permissions as "permissions!: permissions::ChannelPermissions",
				created_at as "created_at!: time::OffsetDateTime"
		"#,
		name,
		r#type,
		permissions,
		channel_id
	)
	.fetch_one(pool)
	.await?)
}

pub async fn delete_channel(pool: impl sqlx::SqliteExecutor<'_>, id: Uuid) -> error::Result<Channel> {
	Ok(sqlx::query_as!(
		Channel,
		r#"
			DELETE FROM
				channels
			WHERE
				id = ?
			RETURNING
				id as "id!: Uuid",
				name,
				type as "type: ChannelType",
				permissions as "permissions!: permissions::ChannelPermissions",
				created_at as "created_at!: time::OffsetDateTime"
		"#,
		id
	)
	.fetch_one(pool)
	.await?)
}

pub async fn get_channels(pool: impl sqlx::SqliteExecutor<'_>) -> error::Result<Vec<Channel>> {
	Ok(sqlx::query_as!(
		Channel,
		r#"
			SELECT
				id as "id!: Uuid",
				name,
				type as "type: ChannelType",
				permissions as "permissions!: permissions::ChannelPermissions",
				created_at as "created_at!: time::OffsetDateTime"
			FROM 
				channels
			ORDER BY
				id ASC
		"#,
	)
	.fetch_all(pool)
	.await?)
}

pub async fn get_channel(pool: impl sqlx::SqliteExecutor<'_>, id: Uuid) -> error::Result<Channel> {
	Ok(sqlx::query_as!(
		Channel,
		r#"
			SELECT
				id as "id!: Uuid",
				name,
				type as "type: ChannelType",
				permissions as "permissions!: permissions::ChannelPermissions",
				created_at as "created_at!: time::OffsetDateTime"
			FROM 
				channels
			WHERE
				id = ?
		"#,
		id,
	)
	.fetch_one(pool)
	.await?)
}
