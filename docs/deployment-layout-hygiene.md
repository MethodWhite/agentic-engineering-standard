# Deployment filesystem layout and cleanup

The normative runtime contract is [`deployment-layout-hygiene`](../skills/deployment-layout-hygiene/SKILL.md); its path taxonomy, safe cleanup procedure, and OH! Connect case note are in the skill's [`layout-policy.md`](../skills/deployment-layout-hygiene/references/layout-policy.md).

For live server path organization, Compose/systemd cleanup, artifact removal, and ownership/permission changes, the `deployment-operations` profile is required. Preserve a healthy active path until references and rollback are proven; never move/delete durable data, backups, or secret files as routine cleanup.
