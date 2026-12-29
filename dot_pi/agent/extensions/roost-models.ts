import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

const ROOST_BASE_URL = "https://roost-api.cerulean.works/v1";

// Used only when the gateway cannot be reached and no cached catalog was saved yet.
const FALLBACK_MODEL_IDS = [
  "deepseek-v4.1-flash",
  "deepseek-v4.1-flash-low",
  "deepseek-v4.1-flash-high",
  "deepseek-v4.1-flash-max",
  "glm-5.4",
  "glm-5.4-low",
  "glm-5.4-high",
  "glm-5.4-max",
];

interface RoostModel {
  id: string;
  max_model_len?: number;
}

function modelConfig(model: RoostModel) {
  return {
    id: model.id,
    name: model.id,
    reasoning: true,
    input: ["text" as const, "image" as const],
    cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
    contextWindow: model.max_model_len ?? 262144,
    maxTokens: 65536,
  };
}

export default function (pi: ExtensionAPI) {
  pi.registerProvider("roost", {
    baseUrl: ROOST_BASE_URL,
    api: "openai-completions",
    async refreshModels(context) {
      const stored = context.stored?.models;
      if (!context.allowNetwork) {
        return stored?.length ? stored : FALLBACK_MODEL_IDS.map((id) => modelConfig({ id }));
      }

      const baseUrl = (context.baseUrl ?? ROOST_BASE_URL).replace(/\/+$/, "");
      const apiKey =
        context.credential?.type === "api_key" ? context.credential.key : process.env.ROOST_KEY;
      const response = await fetch(`${baseUrl}/models`, {
        headers: apiKey ? { Authorization: `Bearer ${apiKey}` } : undefined,
        signal: context.signal,
      });
      if (!response.ok) {
        throw new Error(`Roost model discovery failed: HTTP ${response.status}`);
      }

      const payload = (await response.json()) as { data?: RoostModel[] };
      const models = (payload.data ?? [])
        .filter((model) => typeof model?.id === "string")
        .map(modelConfig);
      if (models.length === 0) {
        throw new Error("Roost model discovery returned no models");
      }

      await context.publish({
        persist: {
          models: models.map((model) => ({
            ...model,
            type: "chat" as const,
            provider: "roost",
            api: "openai-completions" as const,
            baseUrl,
          })),
        },
      });
      return models;
    },
  });
}
