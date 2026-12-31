<script lang="ts">
	import type { Client, GlobalPermission, Role } from "harmon-lib";
	import { faClose, faPen, faPlus, faTrash } from "@fortawesome/free-solid-svg-icons";
	import { push } from "$lib/components/toast.svelte";
	import { error } from "$lib/log";
	import RoleModal from "$lib/components/roleModal.svelte";
	import Fa from "svelte-fa";

	const {
		client,
		onClose
	}: {
		client: Client;
		onClose: () => void;
	} = $props();

	let roles = $state<Role[]>([]);
	let activeCategory = $state<"roles">("roles");
	let showRoleModal = $state(false);
	let editingRole = $state<Role | undefined>();

	async function loadRoles() {
		try {
			roles = await client.listRoles();
		} catch (err) {
			error(err);
			push("Failed to load roles");
		}
	}

	$effect(() => {
		loadRoles();
	});

	function openAddRole() {
		editingRole = undefined;
		showRoleModal = true;
	}

	function openEditRole(role: Role) {
		editingRole = role;
		showRoleModal = true;
	}

	async function onRoleSubmit(name: string, permissions: GlobalPermission[]) {
		try {
			if (editingRole) {
				await client.updateRole(editingRole.id, name, permissions);
				push("Role updated");
			} else {
				await client.createRole(name, permissions);
				push("Role created");
			}

			showRoleModal = false;
			await loadRoles();
		} catch (err) {
			error(err);
			push("Failed to save role");
		}
	}

	async function onDeleteRole(role: Role) {
		try {
			await client.deleteRole(role.id);
			push("Role deleted");
			await loadRoles();
		} catch (err) {
			error(err);
			push("Failed to delete role");
		}
	}
</script>

<div class="fixed inset-0 z-40 flex items-center justify-center backdrop-blur-xs">
	<div
		class="flex h-[70dvh] max-h-[85dvh] w-160 max-w-[90vw] flex-col overflow-hidden rounded-md border border-gray-800 bg-gray-900"
	>
		<div class="relative border-b border-gray-800 p-4">
			<h1 class="text-center text-lg text-white">Server Settings</h1>
			<button
				type="button"
				class="absolute top-4 right-4 cursor-pointer text-white"
				onclick={onClose}
				aria-label="Close"
			>
				<Fa icon={faClose} />
			</button>
		</div>
		<div class="flex min-h-0 grow">
			<aside class="flex w-44 shrink-0 flex-col gap-1 border-r border-gray-800 p-2">
				<button
					type="button"
					onclick={() => (activeCategory = "roles")}
					class={`cursor-pointer rounded-md px-2 py-1.5 text-left text-sm ${
						activeCategory === "roles"
							? "bg-gray-800 text-white"
							: "text-gray-400 hover:bg-gray-800/50 hover:text-white"
					}`}
				>
					Roles
				</button>
			</aside>
			{#if activeCategory === "roles"}
				<main class="flex min-w-0 grow flex-col gap-2 p-4">
					<div class="flex items-center justify-between">
						<h2 class="text-white">Roles</h2>
						<button
							type="button"
							onclick={openAddRole}
							class="flex h-8 w-8 cursor-pointer items-center justify-center rounded-md text-gray-400 transition hover:bg-gray-700 hover:text-white"
							title="Add role"
							aria-label="Add role"
						>
							<Fa icon={faPlus} />
						</button>
					</div>
					<div class="flex min-h-0 grow flex-col gap-1 overflow-y-auto">
						{#each roles as role (role.id)}
							<div
								class="flex items-center gap-2 rounded-md p-1.5 hover:bg-gray-800/50"
							>
								<span class="min-w-0 grow truncate text-white">{role.name}</span>
								<button
									type="button"
									class="flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-md text-gray-400 transition hover:bg-gray-700 hover:text-white"
									onclick={() => openEditRole(role)}
									title="Edit role"
									aria-label="Edit role"
								>
									<Fa icon={faPen} />
								</button>
								<button
									type="button"
									class="flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-md text-gray-400 transition hover:bg-gray-700 hover:text-red-400"
									onclick={() => onDeleteRole(role)}
									title="Delete role"
									aria-label="Delete role"
								>
									<Fa icon={faTrash} />
								</button>
							</div>
						{:else}
							<p class="p-2 text-sm text-gray-500">No roles</p>
						{/each}
					</div>
				</main>
			{/if}
		</div>
	</div>
</div>

{#if showRoleModal}
	<RoleModal
		{client}
		role={editingRole}
		onSubmit={onRoleSubmit}
		onClose={() => (showRoleModal = false)}
	/>
{/if}
