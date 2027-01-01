import { uint8ArrayToZ32, z32toUint8Array } from "./utils.js";
import { Client as JsonRPCClient } from "./jsonrpc.js";
import { getInfo } from "./http.js";
import { DNSClient } from "./pkdns.js";
import { type WebRTCEvent } from "./webrtc.svelte.js";

type Session = {
	isAdmin: boolean;
	authToken: string;
	currentChannel?: CurrentChannel;
	channelList: Channel[];
	globalPermissions: GlobalPermission[];
	profile?: Profile;
	iceServers: RTCIceServer[];
};

type ConnectionData = {
	id: string;
};

export class Client {
	private _url = $state("");
	private _rpc: JsonRPCClient<ClientToServerEvents, ServerToClientEvents>;
	private _session = $state<Session | undefined>();
	private _serverInfo = $state<ServerInfo | undefined>();
	private _connectionData = $state<ConnectionData | undefined>();

	public readonly publicKey: Uint8Array;
	public readonly publicKeyZ32: string;

	public onConnectionReady?: () => void;
	public onConnectionClosed?: () => void;
	public onMessageReceived?: (message: Message) => void;
	public onMessageDeleted?: (message: Message) => void;
	public onChannelMemberJoined?: (member: ChannelMember) => void;
	public onChannelMemberLeft?: (member: ChannelMember) => void;
	public onWebRTCEvent?: (socketId: string, event: WebRTCEvent) => void;

	public close: typeof JsonRPCClient.prototype.close;

	static async init(publicKey: Uint8Array) {
		const dns = new DNSClient();
		const publicKeyZ32 = uint8ArrayToZ32(publicKey);
		const url = await dns.resolveUrl(publicKeyZ32);

		if (!url) {
			throw new Error("Could not resolve URL for the given public key");
		}

		return new Client(url, publicKey, publicKeyZ32);
	}

	private constructor(url: string, publicKey: Uint8Array, publicKeyZ32: string) {
		this._rpc = new JsonRPCClient(`${url}/ws`);
		this._url = url;

		this.publicKey = publicKey;
		this.publicKeyZ32 = publicKeyZ32;

		this.close = this._rpc.close.bind(this._rpc);

		this._rpc.onOpen = async () => {
			this._serverInfo = await this.getInfo();
		};
		this._rpc.onClose = () => {
			this._session = undefined;
			this._serverInfo = undefined;
			this._connectionData = undefined;

			this.onConnectionClosed?.();
		};

		this._rpc.on("connectionReady", (id) => {
			this._connectionData = { id };
			this.onConnectionReady?.();
		});

		this._rpc.on("messageReceived", (message) => {
			this.onMessageReceived?.(message);
		});

		this._rpc.on("messageDeleted", (message) => {
			this.onMessageDeleted?.(message);
		});

		this._rpc.on("channelMemberJoined", (member) => {
			this._session!.currentChannel?.members.push(member);

			this.onChannelMemberJoined?.(member);
		});

		this._rpc.on("channelMemberLeft", (member) => {
			this._session!.currentChannel!.members = this._session!.currentChannel!.members.filter(
				(m) => m.socket_id !== member.socket_id
			);
			this.onChannelMemberLeft?.(member);
		});

		this._rpc.on("webRTCEvent", (socketId, event) => {
			this.onWebRTCEvent?.(socketId, event);
		});

		this._rpc.on("channelCreated", (channel) => {
			if (!this._session) return;

			if (!this._session.channelList.some((c) => c.id === channel.id)) {
				this._session.channelList.push(channel);
			}
		});

		this._rpc.on("channelUpdated", (channel) => {
			if (!this._session) return;

			const index = this._session.channelList.findIndex((c) => c.id === channel.id);

			if (index != -1) {
				this._session.channelList[index] = channel;
			}
		});

		this._rpc.on("channelDeleted", (channel) => {
			if (!this._session) return;

			this._session.channelList = this._session.channelList.filter(
				(c) => c.id !== channel.id
			);

			if (this._session.currentChannel?.channel.id === channel.id) {
				this._session.currentChannel = undefined;
			}
		});
	}

	async getInfo() {
		return await getInfo(this._url);
	}

	async requestChallenge(publicKey: Uint8Array) {
		return await this._rpc.call("requestChallenge", uint8ArrayToZ32(publicKey));
	}

	async confirmChallenge(token: string, signature: Uint8Array) {
		return await this._rpc.call("confirmChallenge", token, uint8ArrayToZ32(signature));
	}

	async auth(token: string) {
		const payload = await this._rpc.call("auth", token);

		let [profile, channelList, iceServers, globalPermissions] = await Promise.all([
			this.getProfile(payload.public_key),
			this.listChannels(),
			this.listIceServers(),
			this.getGlobalPermissions()
		]);

		this._session = {
			isAdmin: payload.is_admin,
			authToken: token,
			profile,
			channelList,
			globalPermissions,
			iceServers
		};

		return payload;
	}

	async joinChannel(id: string) {
		if (!this._session) {
			throw new Error("Not authenticated");
		}

		const channel = await this._rpc.call("joinChannel", id);

		this._session.currentChannel = channel;

		return channel;
	}

	async loadMessages(beforeId?: string) {
		return await this._rpc.call("loadMessages", beforeId);
	}

	async sendMessage(message: string, attachments: string[]) {
		return await this._rpc.call("sendMessage", message, attachments);
	}

	async deleteMessage(messageId: string) {
		return await this._rpc.call("deleteMessage", messageId);
	}

	async createChannel(name: string, type: ChannelType, permissions: ChannelPermission[]) {
		return await this._rpc.call("createChannel", name, type, permissions);
	}

	async updateChannel(
		channelId: string,
		name: string,
		type: ChannelType,
		permissions: ChannelPermission[]
	) {
		return await this._rpc.call("updateChannel", channelId, name, type, permissions);
	}

	async deleteChannel(channelId: string) {
		return await this._rpc.call("deleteChannel", channelId);
	}

	async listChannels() {
		return await this._rpc.call("listChannels");
	}

	async listRoles() {
		return await this._rpc.call("listRoles");
	}

	async createRole(name: string, permissions: GlobalPermission[]) {
		return await this._rpc.call("createRole", name, permissions);
	}

	async updateRole(roleId: string, name: string, permissions: GlobalPermission[]) {
		return await this._rpc.call("updateRole", roleId, name, permissions);
	}

	async deleteRole(roleId: string) {
		return await this._rpc.call("deleteRole", roleId);
	}

	async createProfileRole(publicKey: string, roleId: string) {
		return await this._rpc.call("createProfileRole", publicKey, roleId);
	}

	async deleteProfileRole(profileRoleId: string) {
		return await this._rpc.call("deleteProfileRole", profileRoleId);
	}

	async listProfileRoles(publicKey: string) {
		return await this._rpc.call("listProfileRoles", publicKey);
	}

	async createChannelRolePermission(
		channelId: string,
		roleId: string,
		permissions: ChannelPermission[]
	) {
		return await this._rpc.call("createChannelRolePermission", channelId, roleId, permissions);
	}

	async deleteChannelRolePermission(id: string) {
		return await this._rpc.call("deleteChannelRolePermission", id);
	}

	async listChannelRolePermissions(channelId: string) {
		return await this._rpc.call("listChannelRolePermissions", channelId);
	}

	async getGlobalPermissions() {
		return await this._rpc.call("getGlobalPermissions");
	}

	async getChannelPermissions(channelId: string) {
		return await this._rpc.call("getChannelPermissions", channelId);
	}

	async getProfile(public_key?: string) {
		return await this._rpc.call("getProfile", public_key);
	}

	async updateProfile(name: string) {
		const profile = await this._rpc.call("updateProfile", name);
		this._session!.profile = profile;

		return profile;
	}

	async sendWebRTCEvent(socket_id: string, event: WebRTCEvent) {
		await this._rpc.call("sendWebRTCEvent", socket_id, event);
	}

	async listIceServers() {
		return await this._rpc.call("listIceServers");
	}

	get url() {
		return this._url;
	}

	get isAuth() {
		return !!this._session;
	}

	get isAdmin() {
		return this._session?.isAdmin ?? false;
	}

	get channelList() {
		return this._session?.channelList ?? [];
	}

	get globalPermissions() {
		return this._session?.globalPermissions ?? [];
	}

	get currentChannel() {
		return this._session?.currentChannel;
	}

	get profile() {
		return this._session?.profile;
	}

	get serverInfo() {
		return this._serverInfo;
	}

	get isReady() {
		return !!this._connectionData;
	}

	get id() {
		return this._connectionData?.id;
	}

	get iceServers() {
		return this._session?.iceServers ?? [];
	}
}

export type ChannelType = "Text" | "Voice";

export type ChannelPermission = "READ_MESSAGES" | "SEND_MESSAGES";

export type GlobalPermission = ChannelPermission | "MANAGE_ROLES" | "MANAGE_CHANNELS";

export interface Channel {
	id: string;
	name: string;
	type: ChannelType;
	permissions: ChannelPermission[];
}

export interface Message {
	id: string;
	profile: Profile;
	content: string;
	attachments: MessageAttachment[];
	created_at: string;
}

export interface MessageAttachment {
	id: string;
	name: string;
	mime_type: string;
	size: number;
	hash: string;
}

export interface ResponseAuthChallenge {
	token: string;
}

export interface ResponseConfirmAuthChallenge {
	token: string;
	payload: AuthenticatedPayload;
}

export interface AuthenticatedPayload {
	public_key: string;
	is_admin: boolean;
	exp: number;
}

export interface Profile {
	name: string;
	public_key: string;
}

export interface Role {
	id: string;
	name: string;
	permissions: GlobalPermission[];
}

export interface ProfileRole {
	id: string;
	profile: Profile;
	role: Role;
}

export interface ChannelRolePermission {
	id: string;
	channel_id: string;
	role_id: string;
	permissions: ChannelPermission[];
}

export interface ServerInfo {
	title: string;
	public_key: string;
}

export interface ChannelMember {
	profile: Profile;
	socket_id: string;
}

export interface CurrentChannel {
	channel: Channel;
	members: ChannelMember[];
}

interface ServerToClientEvents {
	connectionReady(id: string): void;

	messageReceived(message: Message): void;
	messageDeleted(message: Message): void;

	channelMemberJoined: (member: ChannelMember) => void;
	channelMemberLeft: (member: ChannelMember) => void;
	channelCreated(channel: Channel): void;
	channelUpdated(channel: Channel): void;
	channelDeleted(channel: Channel): void;

	webRTCEvent(socket_id: string, event: WebRTCEvent): void;
}

interface ClientToServerEvents {
	auth(token: string): AuthenticatedPayload;
	requestChallenge(publicKey: string): ResponseAuthChallenge;
	confirmChallenge(token: string, signature: string): ResponseConfirmAuthChallenge;

	sendMessage(message: string, attachments: string[]): void;
	deleteMessage(messageId: string): Message;
	loadMessages(beforeId?: string): Message[];

	joinChannel(channelId: string): CurrentChannel;
	createChannel(name: string, type: ChannelType, permissions: ChannelPermission[]): Channel;
	updateChannel(
		channelId: string,
		name: string,
		type: ChannelType,
		permissions: ChannelPermission[]
	): Channel;
	deleteChannel(channelId: string): Channel;
	listChannels(): Channel[];

	createRole(name: string, permissions: GlobalPermission[]): Role;
	updateRole(roleId: string, name: string, permissions: GlobalPermission[]): Role;
	deleteRole(roleId: string): Role;
	listRoles(): Role[];

	createProfileRole(publicKey: string, roleId: string): ProfileRole;
	deleteProfileRole(profileRoleId: string): ProfileRole;
	listProfileRoles(publicKey: string): ProfileRole[];

	createChannelRolePermission(
		channelId: string,
		roleId: string,
		permissions: ChannelPermission[]
	): ChannelRolePermission;
	deleteChannelRolePermission(id: string): ChannelRolePermission;
	listChannelRolePermissions(channelId: string): ChannelRolePermission[];
	getGlobalPermissions(): GlobalPermission[];
	getChannelPermissions(channelId: string): ChannelPermission[];

	updateProfile(name: string): Profile;
	getProfile(public_key?: string): Profile | undefined;

	sendWebRTCEvent(socketId: string, event: WebRTCEvent): void;
	listIceServers(): RTCIceServer[];
}
