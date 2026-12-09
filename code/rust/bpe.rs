use std::collections::BTreeMap;
type Token = Vec<u8>;
type Rule = (Token,Token);
fn bytes_as_tokens(s: &str) -> Vec<Token> {
    s.bytes().map(|b|vec![b]).collect()
}
fn merge(row:&[Token], rule:&Rule)->Vec<Token> {
    let mut out=vec![];
    let mut i=0;
    while i<row.len() {
        if i+1<row.len() && row[i]==rule.0 && row[i+1]==rule.1 {
            out.push([row[i].as_slice(),row[i+1].as_slice()].concat());
            i+=2;
        } else {
            out.push(row[i].clone());
            i+=1;
        }
    }
    out
}
fn train(pieces:&[&str],budget:usize)->Vec<Rule> {
    let mut rows:Vec<_>=pieces.iter().map(|s|bytes_as_tokens(s)).collect();
    let mut rules=vec![];
    for _ in 0..budget {
        let mut counts=BTreeMap::<Rule,usize>::new();
        for row in &rows { for w in row.windows(2) {
            *counts.entry((w[0].clone(),w[1].clone())).or_default()+=1;
        } }
        let Some((rule,_))=counts.into_iter().max_by(|(p,n),(q,m)|
            n.cmp(m).then_with(||q.cmp(p))) else {break};
        rows=rows.iter().map(|r|merge(r,&rule)).collect();
        rules.push(rule);
    }
    rules
}
fn encode(text:&str,rules:&[Rule])->Vec<Token> {
    rules.iter().fold(bytes_as_tokens(text),|row,rule|merge(&row,rule))
}
fn main() {
    assert_eq!(train(&["aaaa"],1),vec![(vec![b'a'],vec![b'a'])]);
    assert_eq!(encode("aaaa",&train(&["aaaa"],1)),vec![b"aa".to_vec(),b"aa".to_vec()]);
    assert_eq!(train(&["ab","ba"],1),vec![(vec![b'a'],vec![b'b'])]);
    let corpus=["papaya","papaya","paper","tape","café","茶"];
    let reverse:Vec<_>=corpus.into_iter().rev().collect();
    let mut cases=vec![String::new()];
    let mut layer=cases.clone();
    for _ in 0..5 {
        layer=layer.iter().flat_map(|p|["a","p","é","茶"].map(|x|p.clone()+x)).collect();
        cases.extend(layer.iter().cloned());
    }
    let mut tested=0;
    for budget in 0..12 {
        let rules=train(&corpus,budget);
        assert_eq!(rules,train(&reverse,budget));
        for text in &cases {
            let tokens=encode(text,&rules);
            assert_eq!(tokens.concat(),text.as_bytes());
            assert!(tokens.len()<=text.len());
            tested+=1;
        }
    }
    println!("{tested} UTF-8 round trips across merge budgets, plus ties and overlaps");
}
