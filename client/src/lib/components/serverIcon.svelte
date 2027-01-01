<script lang="ts">
	import { faHashtag, faTrash, faTriangleExclamation } from "@fortawesome/free-solid-svg-icons";
	import { getInfo } from "harmon-lib/http";
	import { DNSClient } from "harmon-lib/pkdns";
	import { contextMenu, type MenuItem } from "$lib/components/contextMenu.svelte";
	import Loading from "./loading.svelte";
	import Fa from "svelte-fa";

	type ServerIconProps = {
		active?: boolean;
		onClick: () => void;
		onRemove: () => void;
		publicKey: string;
	};

	const { active = false, onClick, onRemove, publicKey }: ServerIconProps = $props();

	const menuItems: MenuItem[] = $derived([
		{ label: "Copy PublicKey", icon: faHashtag, onSelect: copyPublicKey },
		{ label: "Remove Server", icon: faTrash, danger: true, onSelect: onRemove }
	]);

	function copyPublicKey() {
		navigator.clipboard.writeText(publicKey);
	}

	async function get_data() {
		const dnsClient = new DNSClient();

		const url = await dnsClient.resolveUrl(publicKey);

		if (!url) {
			throw new Error("Failed to resolve URL for public key: " + publicKey);
		}

		const data = await getInfo(url);

		return { data, url };
	}

	const data = get_data();
</script>

{#await data}
	<button
		class="group relative flex h-12 w-12 cursor-pointer flex-col items-center justify-center rounded-xl bg-raised shadow-sm shadow-black/20 transition-transform hover:scale-105"
		onclick={onClick}
		use:contextMenu={menuItems}
	>
		<span
			class="absolute top-1/2 -left-2 w-1 -translate-y-1/2 rounded-r-full bg-ink transition-all duration-200 {active
				? 'h-8'
				: 'h-0 group-hover:h-5'}"
		></span>
		<Loading />
		<div
			class="pointer-events-none absolute left-full ml-2 flex translate-x-2 items-center justify-center rounded-md bg-pop px-2 py-1 text-sm whitespace-nowrap opacity-0 shadow-lg shadow-black/40 transition-all duration-200 group-hover:translate-x-0 group-hover:opacity-100"
		>
			<p>Loading...</p>
		</div>
	</button>
{:then { data, url }}
	<button
		class="group relative flex h-12 w-12 cursor-pointer flex-col items-center justify-center rounded-xl transition-transform hover:scale-105"
		onclick={onClick}
		use:contextMenu={menuItems}
	>
		<span
			class="absolute top-1/2 -left-2 w-1 -translate-y-1/2 rounded-r-full bg-ink transition-all duration-200 {active
				? 'h-8'
				: 'h-0 group-hover:h-5'}"
		></span>
		<img src={`${url}/icon`} alt="icon" class="h-12 w-12 rounded-xl object-cover shadow-sm shadow-black/20" />
		<div
			class="pointer-events-none absolute left-full ml-2 flex translate-x-2 items-center justify-center rounded-md bg-pop px-2 py-1 text-sm whitespace-nowrap opacity-0 shadow-lg shadow-black/40 transition-all duration-200 group-hover:translate-x-0 group-hover:opacity-100"
		>
			<p>{data.title}</p>
		</div>
	</button>
{:catch error}
	<button
		class="group relative flex h-12 w-12 cursor-pointer flex-col items-center justify-center rounded-xl bg-raised text-ink-muted shadow-sm shadow-black/20 transition-transform hover:scale-105"
		onclick={onClick}
		use:contextMenu={menuItems}
	>
		<span
			class="absolute top-1/2 -left-2 w-1 -translate-y-1/2 rounded-r-full bg-ink transition-all duration-200 {active
				? 'h-8'
				: 'h-0 group-hover:h-5'}"
		></span>
		<Fa icon={faTriangleExclamation} />
		<div
			class="pointer-events-none absolute left-full ml-2 flex translate-x-2 items-center justify-center rounded-md bg-pop px-2 py-1 text-sm whitespace-nowrap opacity-0 shadow-lg shadow-black/40 transition-all duration-200 group-hover:translate-x-0 group-hover:opacity-100"
		>
			<p>{error.message}</p>
		</div>
	</button>
{/await}
