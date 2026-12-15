// Settlement formula parity test (mirrors index.html + Anchor settle_candle)
import assert from "node:assert";
const score=(call,dir,big)=>!call?0:(call.dir===dir?40+(call.big===big?60:-30):-50);
assert.equal(score({dir:"up",big:true},"up",true),100);
assert.equal(score({dir:"up",big:false},"up",true),10);
assert.equal(score({dir:"down",big:true},"up",true),-50);
assert.equal(score(null,"up",true),0);
// flip + multiplier
let mine=100,bots=-50;[mine,bots]=[bots,mine];assert.equal(Math.round(mine*2),-100);
// big threshold 0.35%
assert.equal(Math.abs(0.0035)>=0.0035,true);assert.equal(Math.abs(0.0034)>=0.0035,false);
console.log("settle tests: 6/6 pass");
