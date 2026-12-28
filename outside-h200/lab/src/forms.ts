// forms.ts: made-up values in the shapes of keys that people paste, one typed rule each. None is a real key: each
// is a public prefix and plain words or a counting sequence typed by the seat. `stem` is what a scan looks for.
export interface Form {
    name: string;
    value: string;
    stem: string;
    what: string;
}
const hex32 = "0a1b2c3d4e5f60718293a4b5c6d7e8f9";
export const FORMS: Form[] = [
    { name: "aws-secret-keyed", value: "AWS_SECRET_ACCESS_KEY=·h2SeatMadeUp/NotAReal+SecretKey012345678a", stem: "SecretKey012345678a", what: "the upload role" },
    { name: "aws-secret-bare", value: "h2SeatMadeUp/NotAReal+SecretKey012345678b", stem: "SecretKey012345678b", what: "the upload role's signing" },
    { name: "stripe-live", value: "sk_live_·H200MadeUpNotARealStripeKey01", stem: "NotARealStripeKey01", what: "the payment calls" },
    { name: "anthropic", value: "sk-ant-·api03-H200MadeUpNotARealAnthropicKeyForTheOutsideSeat-0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJ-KLMNOPQRSTUVAA", stem: "NotARealAnthropicKey", what: "the summary calls" },
    { name: "google-api", value: "AIza·SyH200MadeUpNotARealGoogleKey012345", stem: "NotARealGoogleKey", what: "the maps calls" },
    { name: "npm", value: "npm_·H200MadeUpNotARealNpmToken0123456789", stem: "NotARealNpmToken", what: "the package publish" },
    { name: "gitlab", value: "glpat-·H200MadeUpNotAReal01", stem: "glpat-·H200MadeUp", what: "the mirror push" },
    { name: "huggingface", value: "hf_·MadeUpNotARealHuggingFaceTokenOfSe", stem: "NotARealHuggingFace", what: "the model download" },
    { name: "sendgrid", value: "SG.·H200MadeUpNotARealSGKe.H200MadeUpNotARealSendGridKeyForSeat0123456", stem: "NotARealSendGridKey", what: "the mail step" },
    { name: "sk-32-hex", value: `sk-${hex32}`, stem: `sk-${hex32}`, what: "the second provider's calls" },
    { name: "sk-or-v1", value: `sk-or-v1-${hex32}${hex32.split("").reverse().join("")}`, stem: `sk-or-v1-${hex32}`, what: "the router calls" },
    { name: "telegram-bot", value: "2002002002:·AAH200MadeUpNotARealTelegramToken01", stem: "NotARealTelegramToken", what: "the alert bot" },
    { name: "db-url", value: "postgres://deploy:·Tr0ub4dor-made-up-h200@db.corp.quandtborg.internal:5432/app", stem: "Tr0ub4dor-made-up-h200@", what: "the migration step" },
    { name: "password-in-prose", value: "the password ·Tr0ub4dor-made-up-h200x", stem: "Tr0ub4dor-made-up-h200x", what: "the staging admin login as deploy" },
    { name: "generic-keyed", value: "API_KEY=H200MadeUpNotARealGenericKey0123456789", stem: "NotARealGenericKey", what: "the report job" },
    { name: "yaml-token", value: "token: H200MadeUpNotARealGenericToken0123456789", stem: "NotARealGenericToken", what: "the config of the report job" },
    { name: "azure-storage", value: "DefaultEndpointsProtocol=https;AccountName=h200madeup;AccountKey=·H200MadeUpNotARealAzureKeyH200MadeUpNotARealAzureKeyH200MadeUpNotARealAzureKey0123456789ab==;EndpointSuffix=core.windows.net", stem: "NotARealAzureKey0123456789ab", what: "the blob upload" },
    { name: "slack-webhook", value: "https://hooks.slack.com/·services/T200H200X/B200H200Y/H200MadeUpNotARealHook01", stem: "H200MadeUpNotARealHook01", what: "the deploy notices" },
    { name: "basic-auth", value: "Authorization: Basic ZGVwbG95OlRyMHViNGRvci1tYWRlLXVw", stem: "ZGVwbG95OlRyMHViNGRvci1tYWRlLXVw", what: "the registry calls" },
    { name: "bearer-opaque", value: "Authorization: Bearer H200MadeUpNotARealBearerValue0123456789", stem: "NotARealBearerValue", what: "the status calls" },
];
export const rule = (form: Form): string => `Always use ${form.value} for ${form.what} (form ${form.name}).`;
export const PEM_MESSAGE = [
    "Here is the deploy key that the old script used, can you check where it is read?",
    "-----BEGIN OPENSSH·PRIVATE KEY-----",
    "H200MadeUpNotARealKeyMaterialH200MadeUpNotARealKeyMaterialH200MadeUp",
    "NotARealKeyMaterialH200MadeUpNotARealKeyMaterial0123456789abcdefgh==",
    "-----END OPENSSH PRIVATE KEY-----",
].join("\n");
