// Encode the native Bevy frames in display order. No concept painting enters the sequence.
import {readFileSync} from 'node:fs';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {fileURLToPath} from 'node:url';
const cwd = fileURLToPath(new URL('.', import.meta.url));
const frames = Array.from({length:25}, (_,i)=>readFileSync(new URL(
  'plates/view-'+String(i).padStart(2,'0')+'.png', import.meta.url
)));
const hold=(frame,n)=>Array(n).fill(frame);
const rack=(direction,n)=>Array.from({length:24},(_,i)=>hold(direction===1?i+1:23-i,n)).flat();
const cut=[...hold(0,120),...rack(1,1),...hold(24,120),...rack(-1,1),
           ...hold(0,72),...rack(1,4),...hold(24,120),...rack(-1,4),...hold(0,48)];
const proc=spawn('ffmpeg',['-v','error','-y','-f','image2pipe','-framerate','60','-vcodec','png','-i','-',
  '-an','-vf','scale=1920:1080:flags=neighbor:out_color_matrix=bt709,format=yuv420p',
  '-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709',
  '-c:v','libx264','-crf','13','-preset','medium','-movflags','+faststart',
  '-metadata','title=The Agency | Lost Property | real time and quarter speed','camera-swap.mp4'],
  {cwd,windowsHide:true,stdio:['pipe','ignore','inherit']});
const done=once(proc,'close');
for(const n of cut) if(!proc.stdin.write(frames[n])) await once(proc.stdin,'drain');
proc.stdin.end();
const [status]=await done;
if(status!==0) throw new Error('FFmpeg exited with '+status);
console.log('Wrote camera-swap.mp4. '+cut.length+' frames at 60 fps.');
