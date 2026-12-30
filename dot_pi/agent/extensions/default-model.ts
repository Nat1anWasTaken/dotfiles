import { type ExtensionAPI, getAgentDir, SettingsManager } from "@earendil-works/pi-coding-agent";

// Enter in /model also saves the model as the default, as Ctrl+S does there.
// Cycling with Ctrl+P stays limited to the session.
export default function (pi: ExtensionAPI) {
  pi.on("model_select", async (event, ctx) => {
    if (event.source !== "set" || ctx.mode !== "tui") return;

    // Writes only the two default-model fields, under pi's own lock on the settings file.
    const settings = SettingsManager.create(ctx.cwd, getAgentDir(), { projectTrusted: false });
    const { provider, id } = event.model;
    if (settings.getDefaultProvider() !== provider || settings.getDefaultModel() !== id) {
      settings.setDefaultModelAndProvider(provider, id);
      await settings.flush();
    }
    for (const { error } of settings.drainErrors()) {
      ctx.ui.notify(`Could not save the default model: ${error.message}`, "error");
    }
  });
}
