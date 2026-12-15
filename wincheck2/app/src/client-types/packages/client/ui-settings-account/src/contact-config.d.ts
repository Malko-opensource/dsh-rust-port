import z from "../../../../../gateway/declarations/vendor/schemastery/src/index.js";
export interface ContactConfig {
    contactFormUrl: string;
    contactSource: string;
}
export declare const ContactConfigFields: {
    contactFormUrl: z<string, string, "defined">;
    contactSource: z<string, string, "defined">;
};
export declare const ContactConfig: z<Partial<ContactConfig>, ContactConfig>;
export declare const CONTACT_CONFIG_GLOBAL = "__DSH_CONTACT_CONFIG__";
