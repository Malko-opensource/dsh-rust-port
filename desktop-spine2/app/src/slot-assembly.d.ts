// Root render output is supplied by the installed presentation framework.
export interface AssemblyDeps<Result> {
  ctx: { slots: { renderSlot(key: "root", owner: Record<string, never>): Result } };
}
export declare function buildRenderApp<Result>(deps: AssemblyDeps<Result>): () => Result;
