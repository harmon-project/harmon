<script lang="ts">
	import type { Client, GlobalPermission, Role } from "harmon-lib";
	import { faClose } from "@fortawesome/free-solid-svg-icons";
	import Fa from "svelte-fa";

	const {
		client,
		role,
		onSubmit,
		onClose
	}: {
		client: Client;
		role?: Role;
		onSubmit: (name: string, permissions: GlobalPermission[]) => Promise<void> | void;
		onClose: () => void;
	} = $props();

	const isEditing = $derived(role !== undefined);

	const allPermissionOptions: { value: GlobalPermission; label: string }[] = [
		{ value: "READ_MESSAGES", label: "Read messages" },
		{ value: "SEND_MESSAGES", label: "Send messages" },
		{ value: "MANAGE_CHANNELS", label: "Manage channels" },
		{ value: "MANAGE_ROLES", label: "Manage roles" }
	];

	const permissionOptions = $derived(
		allPermissionOptions.filter((option) => client.globalPermissions.includes(option.value))
	);

	let name = $state("");
	let permissions = $state<GlobalPermission[]>([]);

	$effect(() => {
		name = role?.name ?? "";
		permissions = role?.permissions ?? [];
	});

	const trimmedName = $derived(name.trim());

	function togglePermission(permission: GlobalPermission) {
		permissions = permissions.includes(permission)
			? permissions.filter((p) => p !== permission)
			: [...permissions, permission];
	}

	function submit(event: SubmitEvent) {
		event.preventDefault();

		onSubmit(trimmedName, permissions);
	}
</script>

<div class="fixed inset-0 z-50 flex items-center justify-center backdrop-blur-xs">
	<form
		class="relative flex w-80 max-w-[90vw] flex-col gap-4 rounded-md border border-gray-800 bg-gray-900 p-4"
		onsubmit={submit}
	>
		<button
			type="button"
			class="absolute top-4 right-4 cursor-pointer text-white"
			onclick={onClose}
			aria-label="Close"
		>
			<Fa icon={faClose} />
		</button>
		<div class="flex flex-col gap-2">
			<label for="role-name" class="text-white">Name</label>
			<input
				bind:value={name}
				id="role-name"
				type="text"
				maxlength="100"
				placeholder="role-name"
				class="rounded-md bg-gray-800 p-2 text-white"
			/>
		</div>
		<div class="flex flex-col gap-2">
			<span class="text-white">Permissions</span>
			<div class="flex flex-col gap-1">
				{#each permissionOptions as option}
					<label
						class="flex cursor-pointer items-center gap-2 rounded-md p-1.5 hover:bg-gray-800"
					>
						<input
							type="checkbox"
							checked={permissions.includes(option.value)}
							onchange={() => togglePermission(option.value)}
							class="h-4 w-4 cursor-pointer accent-blue-500"
						/>
						<span class="text-sm text-white">{option.label}</span>
					</label>
				{/each}
			</div>
		</div>
		<button
			type="submit"
			disabled={!(trimmedName.length > 0)}
			class="w-full cursor-pointer rounded-md bg-gray-800 p-2 text-white disabled:cursor-not-allowed disabled:opacity-50"
		>
			{isEditing ? "Save" : "Create"}
		</button>
	</form>
</div>
