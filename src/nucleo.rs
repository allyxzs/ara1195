
#[derive(Debug,Clone,PartialEq)]
pub struct Item{pub name:String,pub qty:i64,pub min_qty:i64,pub expires_days:i64}
#[derive(Debug,Clone,PartialEq)]
pub struct Row{pub name:String,pub status:String,pub value:i64}
pub fn demo_items()->Vec<Item>{vec![
 Item{name:"Sterile gauze".into(),qty:10,min_qty:6,expires_days:180},
 Item{name:"Adhesive bandages".into(),qty:4,min_qty:10,expires_days:90},
 Item{name:"Antiseptic wipes".into(),qty:12,min_qty:8,expires_days:20},
 Item{name:"Elastic bandage".into(),qty:2,min_qty:2,expires_days:400},
 Item{name:"Disposable gloves".into(),qty:0,min_qty:4,expires_days:60},
 Item{name:"Saline solution".into(),qty:1,min_qty:2,expires_days:-5}]}
pub fn classify(i:&Item)->Row{
 if i.expires_days<0||i.qty<=0{Row{name:i.name.clone(),status:"critical".into(),value:0}}
 else if i.qty<i.min_qty{Row{name:i.name.clone(),status:"attention".into(),value:40}}
 else if i.expires_days<=30{Row{name:i.name.clone(),status:"attention".into(),value:60}}
 else{Row{name:i.name.clone(),status:"ok".into(),value:100}}}
pub fn analyze(items:&[Item])->(i64,i64,Vec<Row>){
 let rows:Vec<Row>=items.iter().map(classify).collect();
 let score=if rows.is_empty(){0}else{rows.iter().map(|r|r.value).sum::<i64>()/rows.len() as i64};
 let alerts=rows.iter().filter(|r|r.status!="ok").count() as i64;(score,alerts,rows)}
fn num(s:&str,key:&str)->i64{
 if let Some(p)=s.find(key){let rest=&s[p+key.len()..];let mut out=String::new();
  for c in rest.chars(){if c=='-'&&out.is_empty(){out.push(c)}else if c.is_ascii_digit(){out.push(c)}else if !out.is_empty(){break}}
  out.parse().unwrap_or(0)}else{0}}
fn txt(s:&str,key:&str)->String{
 if let Some(p)=s.find(key){let rest=&s[p+key.len()..];
  if let Some(q)=rest.find('"'){let rest2=&rest[q+1..];
   if let Some(e)=rest2.find('"'){return rest2[..e].to_string()}}}String::new()}
pub fn parse_items(json:&str)->Vec<Item>{
 json.split('{').skip(1).filter(|c|c.contains("name")).map(|c|Item{
  name:txt(c,"\"name\""),qty:num(c,"\"qty\""),min_qty:num(c,"\"min_qty\""),expires_days:num(c,"\"expires_days\"")}).collect()}
pub fn summary_json(items:&[Item])->String{
 let (score,alerts,rows)=analyze(items);
 let its:Vec<String>=rows.iter().map(|r|format!("{{\"name\":\"{}\",\"status\":\"{}\",\"value\":{}}}",r.name.replace('"',""),r.status,r.value)).collect();
 format!("{{\"score\":{},\"total\":{},\"alerts\":{},\"items\":[{}]}}",score,rows.len(),alerts,its.join(","))}
