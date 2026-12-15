declare const BRAND: unique symbol;
export type Branded<B extends string> = string & {
    readonly [BRAND]: B;
};
export type BrandedNumber<B extends string> = number & {
    readonly [BRAND]: B;
};
export declare function brandString<T extends Branded<string>>(value: string | T): T;
export declare function brandNumber<T extends BrandedNumber<string>>(value: number | T): T;
export {};
