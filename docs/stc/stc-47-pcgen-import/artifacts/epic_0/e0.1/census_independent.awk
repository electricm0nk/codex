/^#/||$0==""{next}
{sub(/\r$/,"")}
$1~/^CLASS:/{n=substr($1,7); raw[n]=1; sub(/\.(MOD|FORGET)$/,"",n); C[n]=1; if(n~/\.(COPY)/) odd[n]=1
  for(i=2;i<=NF;i++){ if($i~/^TYPE:/){t=substr($i,6); k=split(t,a,"."); for(j=1;j<=k;j++) if(a[j]=="Monster") M[n]=1}
    if($i=="VISIBLE:NO") V[n]=1; if($i~/^LEVEL:/) K[n]=1}; next}
{for(i=2;i<=NF;i++) if($i~/^MONSTERCLASS:/){mc++; RR[$1]=1; if($1~/\.(MOD|COPY)/) dm++; break}}
END{for(k in raw)r++; for(k in C)c++; for(k in M)m++; for(k in K)kk++; for(k in V)v++; for(k in RR)rr++; for(k in odd){o++; print "odd:",k}
for(k in C) if(k in RR) both++
print "rawclass",r,"class",c,"monster",m,"kit",kk,"hidden",v,"mclines",mc,"racenames",rr,"modcopy",dm+0,"class&race",both+0}
# either per distinct name (class or race named alike counts once)
END{for(k in M)E[k]=1; for(k in K)E[k]=1; for(k in RR)E[k]=1; for(k in E)e++; print "either-names",e}
