use ported_runtime::{data_values::Value, latest_observers::*};
use serde_json::{json, Value as Json};
use std::{cell::{Cell,RefCell},collections::VecDeque,rc::Rc};

trait Api {
    fn create(queue:Queue, inspect:Inspection)->Self;
    fn snapshot(&self)->Value;
    fn subscribe(&self,f:Listener)->Rc<dyn Fn()>;
    fn refresh(&self)->Promise<()>;
    fn stop(&self);
    fn prepare(&self)->bool;
    fn cancel(&self)->Option<Promise<()>>;
}
type Log = Rc<RefCell<Vec<Json>>>;
type Tasks = Rc<RefCell<VecDeque<Box<dyn FnOnce()>>>>;
fn tick(queue:&Tasks) {
    let stop=Rc::new(Cell::new(false));
    let marker=stop.clone();
    queue.borrow_mut().push_back(Box::new(move ||marker.set(true)));
    while !stop.get() {
        let job=queue.borrow_mut().pop_front().unwrap();
        job();
    }
}
fn units(s:&str)->Vec<u16>{s.encode_utf16().collect()}
fn broken(s:&str,u:u16)->Vec<u16>{let mut v=units(s);v.push(u);v}
fn status(v:Vec<u16>)->Value{object([(units("status"),Value::Text(v))])}
fn same(a:&Value,b:&Value)->bool{matches!((a,b),(Value::Object(a),Value::Object(b)) if Rc::ptr_eq(a,b))}
fn record<T:Api>(o:&T,log:&Log,name:&str){
    let Value::Object(value)=o.snapshot() else{panic!()};
    let obj=value.borrow();
    let entries=obj.own_keys().into_iter().map(|key|{
        let Some(Value::Text(text))=obj.get(key) else{panic!()};
        json!([String::from_utf16(key).unwrap(),text])
    }).collect::<Vec<_>>();
    log.borrow_mut().push(json!([name,entries]));
}
fn rejection(f:impl Fn()->Result<Vec<u16>,Thrown>+'static)->Thrown{Thrown(Rc::new(f))}
fn watch(p:Promise<()>,trace:&Log,label:&'static str,sentinel:&Thrown){
    let trace=trace.clone();let sentinel=sentinel.clone();
    p.then(move|result|{let tag=match result{Ok(())=>"ok",Err(e) if Rc::ptr_eq(&e.0,&sentinel.0)=>"same",Err(_)=>"error"};
        trace.borrow_mut().push(json!(format!("{label}:{tag}")));});
}
fn listener(trace:&Log,label:&'static str)->Listener{
    let log=trace.clone();Rc::new(move||{log.borrow_mut().push(json!(label));Ok(())})
}
fn scenario<T:Api+'static>()->Vec<Json> {
    let trace:Log=Rc::default();let jobs:Tasks=Rc::default();
    let queue:Queue={let jobs=jobs.clone();Rc::new(move |f|jobs.borrow_mut().push_back(f))};
    let waits:Rc<RefCell<Vec<Resolver<Value>>>>=Rc::default();
    let mode=Rc::new(Cell::new(0));let sentinel=rejection(||Ok(units("sentinel")));
    let inspect:Inspection={
        let q=queue.clone();let waiting=waits.clone();let m=mode.clone();let log=trace.clone();let sentinel=sentinel.clone();
        Rc::new(move||{
            log.borrow_mut().push(json!("inspect"));
            match m.get(){
                1=>Err(rejection(||Ok(broken("sync",0xd800)))),
                2=>{let sentinel=sentinel.clone();Err(rejection(move||Err(sentinel.clone())))},
                _=>{let (p,r)=Promise::deferred(q.clone());waiting.borrow_mut().push(r);Ok(p)}
            }
        })
    };
    let o=Rc::new(T::create(queue.clone(),inspect.clone()));let original=o.snapshot();
    trace.borrow_mut().push(json!(same(&o.snapshot(),&original)));
    trace.borrow_mut().push(json!(!same(&T::create(queue.clone(),inspect.clone()).snapshot(),&original)));
    let third=listener(&trace,"third");
    let remove_second:Rc<RefCell<Option<Rc<dyn Fn()>>>>=Rc::default();
    let first:Listener={
        let log=trace.clone();let remover=remove_second.clone();let owner=o.clone();
        Rc::new(move||{log.borrow_mut().push(json!("first"));(remover.borrow().as_ref().unwrap())();
            let _=owner.subscribe(third.clone());Ok(())})
    };
    let remove_first=o.subscribe(first.clone());let duplicate=o.subscribe(first);
    *remove_second.borrow_mut()=Some(o.subscribe(listener(&trace,"second")));
    let observe=|p,label|watch(p,&trace,label,&sentinel);
    observe(o.refresh(),"older");observe(o.refresh(),"newer");
    let newer=status(broken("new",0xdfff));waits.borrow()[1].settle(Ok(newer.clone()));
    record(&*o,&trace,"before");tick(&jobs);record(&*o,&trace,"one");tick(&jobs);record(&*o,&trace,"two");tick(&jobs);
    trace.borrow_mut().push(json!(same(&o.snapshot(),&newer)));
    waits.borrow()[0].settle(Ok(status(units("old"))));for _ in 0..3{tick(&jobs)}record(&*o,&trace,"older");
    duplicate();remove_first();
    let remove_throw=o.subscribe({let log=trace.clone();let sentinel=sentinel.clone();Rc::new(move||{
        log.borrow_mut().push(json!("throws"));Err(sentinel.clone())})});
    let _=o.subscribe(listener(&trace,"last"));
    observe(o.refresh(),"reject");
    let fail={let log=trace.clone();rejection(move||{log.borrow_mut().push(json!("string"));Ok(broken("bad",0xd800))})};
    waits.borrow().last().unwrap().settle(Err(fail));tick(&jobs);record(&*o,&trace,"rejection-one");tick(&jobs);tick(&jobs);remove_throw();
    mode.set(1);observe(o.refresh(),"sync");record(&*o,&trace,"sync-return");tick(&jobs);record(&*o,&trace,"after-sync");
    mode.set(2);observe(o.refresh(),"convert");tick(&jobs);tick(&jobs);
    mode.set(0);
    if o.prepare(){waits.borrow().last().unwrap().settle(Ok(status(units("prepared"))));}
    if let Some(p)=o.cancel(){observe(p,"cancel");}
    for _ in 0..3{tick(&jobs)}
    observe(o.refresh(),"stopped");o.stop();let _=o.subscribe(listener(&trace,"post-stop"));
    let late={let log=trace.clone();rejection(move||{log.borrow_mut().push(json!("late-string"));Ok(units("late"))})};
    waits.borrow().last().unwrap().settle(Err(late));for _ in 0..3{tick(&jobs)}record(&*o,&trace,"stopped");
    observe(o.refresh(),"again");waits.borrow().last().unwrap().settle(Ok(status(units("ignored"))));for _ in 0..3{tick(&jobs)}
    let result=trace.borrow().clone(); result
}

impl Api for ported_runtime::latest_observers::port_availability_e8a3ea536611::T_CloudReadiness {
    fn create(q:Queue,i:Inspection)->Self { Self::new(q,i) }
    fn snapshot(&self)->Value { self.m_snapshot() }
    fn subscribe(&self,f:Listener)->Rc<dyn Fn()> { self.m_subscribe(f) }
    fn refresh(&self)->Promise<()> { self.m_refresh() }
    fn stop(&self) { self.m_dispose() }
    fn prepare(&self)->bool { self.m_prepare();true }
    fn cancel(&self)->Option<Promise<()>> { Some(self.m_cancel()) }
}
impl Api for ported_runtime::latest_observers::port_availability_23dc1d5435f5::T_CredentialAvailability {
    fn create(q:Queue,i:Inspection)->Self { Self::new(q,i) }
    fn snapshot(&self)->Value { self.m_snapshot() }
    fn subscribe(&self,f:Listener)->Rc<dyn Fn()> { self.m_subscribe(f) }
    fn refresh(&self)->Promise<()> { self.m_refresh() }
    fn stop(&self) { self.m_stop() }
    fn prepare(&self)->bool { false }
    fn cancel(&self)->Option<Promise<()>> { None }
}
fn main(){println!("{}",serde_json::json!([("packages/experimental/speech-to-text-deepseek/src/availability.ts",scenario::<ported_runtime::latest_observers::port_availability_e8a3ea536611::T_CloudReadiness>()),("packages/experimental/text-to-speech-deepseek/src/availability.ts",scenario::<ported_runtime::latest_observers::port_availability_23dc1d5435f5::T_CredentialAvailability>())]));}
