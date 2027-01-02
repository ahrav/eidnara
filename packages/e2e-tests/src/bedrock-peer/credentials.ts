/** The made-up account that the peer knows, and the model that the scenarios ask. */
export const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
export const MODEL_REF = `amazon-bedrock/${MODEL}`;
export const CREDENTIALS = {
    accessKeyId: "AKIDBEDROCKONLYE2E",
    secretAccessKey: "bedrock/only+e2e/secret",
    sessionToken: "bedrock-only-e2e-session-token",
    region: "us-east-1",
};
export const AWS_ENV: Record<string, string> = {
    AWS_ACCESS_KEY_ID: CREDENTIALS.accessKeyId,
    AWS_SECRET_ACCESS_KEY: CREDENTIALS.secretAccessKey,
    AWS_SESSION_TOKEN: CREDENTIALS.sessionToken,
    AWS_REGION: CREDENTIALS.region,
};
