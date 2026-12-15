import ts from 'typescript';

export const eventsSource='packages/jobs/jobs-local/src/events.ts';
export const eventsTarget='runtime/src/local_jobs/events_derived.rs';

export function localJobEvents(bytes) {
  const tree=ts.createSourceFile(eventsSource,bytes.toString(),ts.ScriptTarget.Latest,true);
  const hub=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==='JobEventHub');
  if(tree.parseDiagnostics.length||!hub)throw Error('Missing original job event hub');
  function guard(name,fragments) {
    const method=hub.members.find(node=>ts.isMethodDeclaration(node)&&node.name.getText()===name);
    const code=method?.getText().replace(/\s+/gu,' ');
    let from=0;
    for(const fragment of fragments){
      const at=code?.indexOf(fragment,from)??-1;
      if(at<0)throw Error('Unmapped job event '+name+': '+fragment);
      from=at+fragment.length;
    }
  }
  guard('subscribe',["filter.owners === 'scope'", 'this.layers.effect(ctx, layer => layer.scoped.append(subscription)', 'this.unscoped.add(subscription)', 'this.unscoped.delete(subscription)']);
  guard('emit',[
    'const ownerId = owner?.id', 'for (const subscription of this.unscoped)',
    "'owner' in filter && ownerId !== undefined && ownerId !== filter.owner",
    'this.deliver(subscription, event)', 'this.layers.global.scoped.values()',
    'owner === undefined ? undefined : scopeOf(owner.ctx)', 'this.layers.chainLayers(scope)',
    'layer.scoped.values()',
  ]);
  guard('deliver',['subscription.listener(event)','catch (error: unknown)','this.warn(']);
  return `// Generated from the pinned job event routing rules.
impl Hub {
    fn emit(&self, owner: Option<&WireText>, scope: Option<&Scope>, event: &JobEvent) {
        self.deliver_in(event, |filter| match filter {
            EventFilter::All => true,
            EventFilter::Owner(target) => owner.is_none_or(|owner| owner == target),
            EventFilter::Scope(_) => false,
        });
        self.deliver_in(event, |filter| matches!(filter, EventFilter::Scope(None)));
        if let Some(scope) = scope.filter(|_| owner.is_some()) {
            let subscribed: Vec<_> = {
                let state = self.0.lock().unwrap();
                scope.chain().into_iter().filter(|ancestor| {
                    state.entries.values().any(|(filter, _)| {
                        matches!(filter, EventFilter::Scope(Some(scope)) if scope.same(ancestor))
                    })
                }).collect()
            };
            for ancestor in subscribed {
                self.deliver_in(event, |filter| {
                    matches!(filter, EventFilter::Scope(Some(scope)) if scope.same(&ancestor))
                });
            }
        }
    }
}
`;
}
