
use ara1195::{nucleo,web,grafico};
#[test] fn demo_score(){let (s,al,rows)=nucleo::analyze(&nucleo::demo_items());assert_eq!(s,50);assert_eq!(al,4);assert_eq!(rows.len(),6);}
#[test] fn expired_is_critical(){let i=nucleo::Item{name:"x".into(),qty:5,min_qty:1,expires_days:-1};assert_eq!(nucleo::classify(&i).status,"critical");}
#[test] fn low_qty_attention(){let i=nucleo::Item{name:"x".into(),qty:1,min_qty:5,expires_days:90};assert_eq!(nucleo::classify(&i).value,40);}
#[test] fn parse_example(){let v=nucleo::parse_items(r#"{"items":[{"name":"Gauze","qty":3,"min_qty":2,"expires_days":100}]}"#);assert_eq!(v.len(),1);assert_eq!(v[0].qty,3);}
#[test] fn i18n_page(){let h=web::pagina();for l in ["en","pt","es"]{assert!(h.contains(&format!("data-lang=\"{}\"",l)));}
 assert!(h.contains("localStorage.getItem(\"ara1195-lang\") || \"en\""));assert!(h.contains("localStorage.setItem(\"ara1195-lang\""));
 assert!(h.contains("<html lang=\"en\">"));assert!(h.contains("NÃO substitui"));assert!(h.contains("NO sustituye"));}
#[test] fn readmes_link(){for f in ["README.md","README.pt-BR.md","README.es.md"]{
 let t=std::fs::read_to_string(f).unwrap();assert!(t[..1200.min(t.len())].contains("README"));assert!(t.contains("assets/demo.gif"));assert!(t.contains("127.0.0.1:11950"));}}
#[test] fn grafico_deterministic(){assert_eq!(grafico::svg(),grafico::svg());assert!(grafico::svg().contains("<svg"));}
