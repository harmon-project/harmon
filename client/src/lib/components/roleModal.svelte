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

<div class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm">
	<form
		class="relative flex w-80 max-w-[90vw] flex-col gap-4 rounded-xl border border-line bg-canvas p-5 shadow-2xl shadow-black/50"
		onsubmit={submit}
	>
		<button
			type="button"
			class="absolute top-3 right-3 flex h-8 w-8 cursor-pointer items-center justify-center rounded-full text-ink-muted transition-colors hover:bg-hover hover:text-ink"
			onclick={onClose}
			aria-label="Close"
		>
			<Fa icon={faClose} />
		</button>
		<h1 class="text-lg font-semibold text-ink">{isEditing ? "Edit Role" : "Create Role"}</h1>
		<div class="flex flex-col gap-2">
			<label for="role-name" class="text-[11px] font-semibold tracking-wide text-ink-faint uppercase">Name</label>
			<input
				bind:value={name}
				id="role-name"
				type="text"
				maxlength="100"
				placeholder="role-name"
				class="rounded-lg bg-rail px-3 py-2 text-ink ring-1 ring-line transition outline-none placeholder:text-ink-faint focus:ring-2 focus:ring-accent"
			/>
		</div>
		<div class="flex flex-col gap-2">
			<span class="text-[11px] font-semibold tracking-wide text-ink-faint uppercase">Permissions</span>
			<div class="flex flex-col gap-1">
				{#each permissionOptions as option}
					<label
						class={`flex cursor-pointer items-center gap-2 rounded-md border p-2 text-sm transition ${
							permissions.includes(option.value)
								? "border-accent/60 bg-accent/10 text-ink"
								: "border-line bg-rail text-ink-muted hover:bg-hover hover:text-ink"
						}`}
					>
						<input
							type="checkbox"
							checked={permissions.includes(option.value)}
							onchange={() => togglePermission(option.value)}
							class="h-4 w-4 cursor-pointer accent-accent"
						/>
						<span>{option.label}</span>
					</label>
				{/each}
			</div>
		</div>
		<button
			type="submit"
			disabled={!(trimmedName.length > 0)}
			class="w-full cursor-pointer rounded-lg bg-accent p-2.5 font-semibold text-white transition-colors hover:bg-accent-hover disabled:cursor-not-allowed disabled:opacity-40"
		>
			{isEditing ? "Save" : "Create"}
		</button>
	</form>
</div>
