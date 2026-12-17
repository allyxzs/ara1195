
use std::io::{Read,Write};
use std::net::TcpListener;
use ara1195::{nucleo,grafico,web};
fn demo_text(){let items=nucleo::demo_items();let (score,alerts,rows)=nucleo::analyze(&items);
 println!("ARA 1195 — First Aid Companion (demo, 2026-12-17)");
 for r in &rows{println!("- {:<22} {:>3}%  {}",r.name,r.value,r.status)}
 println!("readiness {}% · {} items · {} alerts",score,rows.len(),alerts);
 println!("STRONG DISCLAIMER: This tool does NOT replace emergency services or medical care. In an emergency, call your local emergency number immediately and follow professional guidance.");}
fn respond(s:&mut std::net::TcpStream,ct:&str,body:&str){
 let _=write!(s,"HTTP/1.1 200 OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",ct,body.len(),body);}
fn serve(){let l=TcpListener::bind("127.0.0.1:11950").expect("bind");
 println!("http://127.0.0.1:11950");
 for st in l.incoming(){if let Ok(mut s)=st{let mut buf=[0u8;16384];let k=s.read(&mut buf).unwrap_or(0);
  let req=String::from_utf8_lossy(&buf[..k]).to_string();
  if req.starts_with("GET /api/health"){respond(&mut s,"application/json","{\"ok\":true,\"agente\":\"ara1195\",\"porta\":11950}")}
  else if req.starts_with("GET /api/demo"){respond(&mut s,"application/json",&nucleo::summary_json(&nucleo::demo_items()))}
  else if req.starts_with("POST /api/check"){let body=req.split("\r\n\r\n").nth(1).unwrap_or("");
   respond(&mut s,"application/json",&nucleo::summary_json(&nucleo::parse_items(body)))}
  else{respond(&mut s,"text/html; charset=utf-8",&web::pagina())}}}}
fn main(){let args:Vec<String>=std::env::args().skip(1).collect();
 match args.first().map(|s|s.as_str()){
  Some("--version")|Some("version")=>println!("ara1195 1.0.0"),
  Some("demo")=>demo_text(),
  Some("grafico")=>{let out=args.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg");
   std::fs::write(out,grafico::svg()).expect("write grafico");println!("wrote {}",out)},
  Some("check")=>{let path=args.get(1).expect("usage: check exemplo/kit.json");
   let txt=std::fs::read_to_string(path).expect("read example");
   println!("{}",nucleo::summary_json(&nucleo::parse_items(&txt)))},
  Some("serve")=>serve(),
  _=>{demo_text();println!("usage: demo|check <file>|grafico [out]|serve|--version")}}}
