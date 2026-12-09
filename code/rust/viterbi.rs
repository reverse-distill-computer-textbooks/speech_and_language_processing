type Scores=[i64;2];
type Transition=[Scores;2];
fn decode(emissions:&[Scores],tr:Transition)->(i64,Vec<usize>) {
    let Some((&first,rest))=emissions.split_first() else {return (0,vec![])};
    let (mut costs,mut parents)=(first,vec![]);
    for e in rest {
        let p=[0,1].map(|t|usize::from(costs[1]+tr[1][t]>costs[0]+tr[0][t]));
        costs=[0,1].map(|t|e[t]+costs[p[t]]+tr[p[t]][t]);
        parents.push(p);
    }
    let end=usize::from(costs[1]>costs[0]);
    let mut path=vec![end];
    for p in parents.into_iter().rev() { path.push(p[*path.last().unwrap()]); }
    path.reverse();
    (costs[end],path)
}
fn score(path:&[usize],es:&[Scores],tr:Transition)->i64 {
    path.iter().zip(es).map(|(&t,e)|e[t]).sum::<i64>()+
        path.windows(2).map(|p|tr[p[0]][p[1]]).sum::<i64>()
}
fn bits(n:usize,k:usize)->Vec<usize> {(0..n).map(|i|(k>>i)&1).collect()}
fn main() {
    let mut trials=0;
    for n in 0..7 { for mask in 0..1<<n {
        for bias in -6..=6 {
            check_fixture(n,mask,bias,&mut trials);
        }
    }}
    println!("{trials} best-path results agree with exhaustive enumeration");
}
fn check_fixture(n:usize,mask:usize,bias:i64,trials:&mut usize) {
    let es:Vec<_>=bits(n,mask).into_iter().map(|x|if x==1 {[bias,2]} else {[3,-bias]}).collect();
    for tr in [[[0,1],[2,0]],[[3,-4],[-4,3]],[[0,0],[0,0]]] {
        let (best,path)=decode(&es,tr);
        assert_eq!(path.len(),n);
        assert_eq!(score(&path,&es,tr),best);
        assert_eq!((0..1<<n).map(|k|score(&bits(n,k),&es,tr)).max(),Some(best));
        *trials+=1;
    }
}
