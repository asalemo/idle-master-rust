import {launchTestBrowser} from '../../desktop/test-browser.mjs'
import {readFileSync,writeFileSync} from 'node:fs'
import {spawn} from 'node:child_process'
import {once} from 'node:events'
const uri=file=>'data:image/png;base64,'+readFileSync(file).toString('base64')
const scenes=[
['library','01   /   Bibliothèque','Quels jeux ont<br>des cartes ?','Retrouvez les jeux dont le badge Steam indique encore des cartes à obtenir.',0,0,1200],
['saved-session','02   /   Connexion','Retrouvez<br>votre session.','La lecture des badges peut se faire dès l’ouverture, sans lancer de jeu.',0,0,780],
['library','03   /   Sélection','Un jeu à la fois.','Choisissez un titre ou préparez une file. Les jeux privés sont écartés.',615,248,585],
['diagnostics','04   /   Rotation','Le compteur<br>reste à 4 ?','Après le délai choisi, la file avance. Ici, Solar Drift cède sa place après trois minutes.',190,60,820],
['diagnostics','05   /   Vérification','De 5 à 3.','Le badge de Skyline Valley a baissé de deux. Vérifiez la réception des cartes dans l’inventaire Steam.',178,373,505]]
const browser=await launchTestBrowser()
try{
 const page=await browser.newPage({viewport:{width:1280,height:720}})
 await page.setContent(`<style>
 body{margin:0;color:#fbfbff;background:radial-gradient(ellipse at 87% 45%,#3f3168,#141328 59%,#0d0e18);font:24px "Segoe UI",sans-serif}header,footer{display:flex;align-items:center;position:absolute;left:52px;gap:14px;font-weight:650}header{top:43px}footer{bottom:42px;font-size:17px;color:#acaac8;font-weight:400}section{position:absolute;left:52px;top:211px;width:402px}b{color:#77f1c1;font-size:20px}h1{font-size:52px;line-height:1.07;letter-spacing:-2px;margin:20px 0}p{color:#dad7f0;line-height:1.38}aside{position:absolute;right:36px;width:752px;height:520px;top:99px;overflow:hidden;border:1px solid #676186;border-radius:16px;background:#12131c;box-shadow:0 20px 40px #09071580}aside img{position:absolute}i{position:absolute;bottom:0;height:5px;background:#aa90ff;width:100%;transform-origin:left}</style>
 <header><img width="46" src="${uri('desktop/src-tauri/icons/icon.png')}">Idle Master Rust</header>
 <footer>Windows &nbsp; / &nbsp; macOS &nbsp; / &nbsp; Linux &nbsp; · &nbsp; Démonstration simulée</footer><section></section><aside></aside><i></i>`)
 await page.addScriptTag({path:process.argv[2]})
 const enc=spawn('ffmpeg',['-v','error','-y','-f','image2pipe','-framerate','20','-i','-','-threads','2','-c:v','libx264','-preset','veryfast','-crf','17','-pix_fmt','yuv420p','-movflags','+faststart','docs/media/idle-master-fr.mp4'],{windowsHide:true,stdio:['pipe','inherit','inherit']})
 const done=once(enc,'close')
 for(const [index,[name,k,h,t,x,y,w]] of scenes.entries()){
 await page.evaluate(async ([src,k,h,t,x,y,w])=>{
 const a=document.querySelector('aside'),s=document.querySelector('section')
 s.innerHTML='<b>'+k+'</b><h1>'+h+'</h1><p>'+t+'</p>'
 const img=new Image();img.src=src;await img.decode();a.replaceChildren(img)
 const f=752/w
 img.style.cssText='width:'+img.naturalWidth*f+'px;left:'+(-x*f)+'px;top:'+(-y*f)+'px'
 window.tl=gsap.timeline({paused:true}).fromTo('aside',{opacity:0,x:32},{opacity:1,x:0,duration:.48},0).fromTo('section>*',{opacity:0,y:18},{opacity:1,y:0,duration:.38,stagger:.09},0).fromTo(img,{scale:1},{scale:1.035,duration:4.7,ease:'none'},0).to('section>*,aside',{opacity:0,duration:.3},4.7)
 },[uri('target/ui-'+name+'.png'),k,h,t,x,y,w])
 for(let i=0;i<100;i++){
 await page.evaluate(([i,n])=>{window.tl.seek(i/20);document.querySelector('i').style.transform='scaleX('+((100*n+i)/500)+')'},[i,index])
 const frame=await page.screenshot()
 if(i===40)writeFileSync(index===0?'docs/media/preview.png':'target/scene-'+index+'.png',frame)
 if(!enc.stdin.write(frame))await once(enc.stdin,'drain')
 }
 console.log('Scene',index+1)
 }
 enc.stdin.end();if((await done)[0])throw Error('Encode failed')
}finally{await browser.close()}
