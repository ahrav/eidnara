# Outside seat h430: the readers of each probe, by the lists in the head of crates/daemon/tests/portable_isolation.rs.
function inr(c, lo, hi, x) { return (x >= lo && x <= hi) }
BEGIN { FS="|" }
{
  id=$2; gsub(/ /,"",id); split(id,a,"."); c=a[1]+0; n=a[2]+0;
  plugin = (c==1 && (inr(c,8,18,n) || n==23)) || (c==5 && n==6) || (c==6 && (n==4 || n==8 || inr(c,11,21,n) || inr(c,26,29,n) || inr(c,30,32,n)));
  calls = (c==1 && inr(c,19,22,n));
  client = (c==5 && (n==10 || n==11));
  peek = (c==1 && (n==4||n==7||n==9||n==12||n==14||inr(c,19,23,n))) || (c==5 && (n==3||n==6||n==7||n==8||n==9||n==12)) || (c==6 && (n==2||n==3||n==4||n==8||inr(c,11,21,n)||inr(c,26,29,n)));
  kind = plugin ? "plugin-route" : (calls ? "plugin-calls" : (peek ? "gateway+store-peek" : (client ? "contract-client" : "gateway-lines")));
  probe=$3; gsub(/^ +| +$/,"",probe); ans=$4; gsub(/^ +| +$/,"",ans);
  print id "\t" kind "\t" probe "\t" ans
}
