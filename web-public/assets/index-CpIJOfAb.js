(function(){const t=document.createElement("link").relList;if(t&&t.supports&&t.supports("modulepreload"))return;for(const r of document.querySelectorAll('link[rel="modulepreload"]'))s(r);new MutationObserver(r=>{for(const i of r)if(i.type==="childList")for(const o of i.addedNodes)o.tagName==="LINK"&&o.rel==="modulepreload"&&s(o)}).observe(document,{childList:!0,subtree:!0});function n(r){const i={};return r.integrity&&(i.integrity=r.integrity),r.referrerPolicy&&(i.referrerPolicy=r.referrerPolicy),r.crossOrigin==="use-credentials"?i.credentials="include":r.crossOrigin==="anonymous"?i.credentials="omit":i.credentials="same-origin",i}function s(r){if(r.ep)return;r.ep=!0;const i=n(r);fetch(r.href,i)}})();const Ur="modulepreload",qr=function(e){return"/"+e},ss={},Vr=function(t,n,s){let r=Promise.resolve();if(n&&n.length>0){let o=function(d){return Promise.all(d.map(f=>Promise.resolve(f).then(h=>({status:"fulfilled",value:h}),h=>({status:"rejected",reason:h}))))};document.getElementsByTagName("link");const l=document.querySelector("meta[property=csp-nonce]"),c=(l==null?void 0:l.nonce)||(l==null?void 0:l.getAttribute("nonce"));r=o(n.map(d=>{if(d=qr(d),d in ss)return;ss[d]=!0;const f=d.endsWith(".css"),h=f?'[rel="stylesheet"]':"";if(document.querySelector(`link[href="${d}"]${h}`))return;const S=document.createElement("link");if(S.rel=f?"stylesheet":Ur,f||(S.as="script"),S.crossOrigin="",S.href=d,c&&S.setAttribute("nonce",c),document.head.appendChild(S),f)return new Promise((M,B)=>{S.addEventListener("load",M),S.addEventListener("error",()=>B(new Error(`Unable to preload CSS for ${d}`)))})}))}function i(o){const l=new Event("vite:preloadError",{cancelable:!0});if(l.payload=o,window.dispatchEvent(l),!l.defaultPrevented)throw o}return r.then(o=>{for(const l of o||[])l.status==="rejected"&&i(l.reason);return t().catch(i)})};/**
* @vue/shared v3.5.44
* (c) 2018-present Yuxi (Evan) You and Vue contributors
* @license MIT
**/function On(e){const t=Object.create(null);for(const n of e.split(","))t[n]=1;return n=>n in t}const q={},ze=[],Se=()=>{},Hs=()=>!1,zt=e=>e.charCodeAt(0)===111&&e.charCodeAt(1)===110&&(e.charCodeAt(2)>122||e.charCodeAt(2)<97),Zt=e=>e.startsWith("onUpdate:"),X=Object.assign,In=(e,t)=>{const n=e.indexOf(t);n>-1&&e.splice(n,1)},$r=Object.prototype.hasOwnProperty,H=(e,t)=>$r.call(e,t),A=Array.isArray,Ze=e=>Pt(e)==="[object Map]",bn=e=>Pt(e)==="[object Set]",rs=e=>Pt(e)==="[object Date]",O=e=>typeof e=="function",Z=e=>typeof e=="string",Le=e=>typeof e=="symbol",V=e=>e!==null&&typeof e=="object",Bs=e=>(V(e)||O(e))&&O(e.then)&&O(e.catch),Wr=Object.prototype.toString,Pt=e=>Wr.call(e),Kr=e=>Pt(e).slice(8,-1),zr=e=>Pt(e)==="[object Object]",Rn=e=>Z(e)&&e!=="NaN"&&e[0]!=="-"&&""+parseInt(e,10)===e,pt=On(",key,ref,ref_for,ref_key,onVnodeBeforeMount,onVnodeMounted,onVnodeBeforeUpdate,onVnodeUpdated,onVnodeBeforeUnmount,onVnodeUnmounted"),Jt=e=>{const t=Object.create(null);return(n=>t[n]||(t[n]=e(n)))},Zr=/-\w/g,fe=Jt(e=>e.replace(Zr,t=>t.slice(1).toUpperCase())),Jr=/\B([A-Z])/g,et=Jt(e=>e.replace(Jr,"-$1").toLowerCase()),Ds=Jt(e=>e.charAt(0).toUpperCase()+e.slice(1)),rn=Jt(e=>e?`on${Ds(e)}`:""),Ae=(e,t)=>!Object.is(e,t),on=(e,...t)=>{for(let n=0;n<e.length;n++)e[n](...t)},Fs=(e,t,n,s=!1)=>{Object.defineProperty(e,t,{configurable:!0,enumerable:!1,writable:s,value:n})},Gr=e=>{const t=parseFloat(e);return isNaN(t)?e:t};let is;const Gt=()=>is||(is=typeof globalThis<"u"?globalThis:typeof self<"u"?self:typeof window<"u"?window:typeof global<"u"?global:{});function Hn(e){if(A(e)){const t={};for(let n=0;n<e.length;n++){const s=e[n],r=Z(s)?ei(s):Hn(s);if(r)for(const i in r)t[i]=r[i]}return t}else if(Z(e)||V(e))return e}const Yr=/;(?![^(]*\))/g,Qr=/:([^]+)/,Xr=/"(?:[^"\\]|\\[^])*"|'(?:[^'\\]|\\[^])*'|\\[^]|\/\*[^]*?\*\//g;function ei(e){const t={};return e.replace(Xr,n=>n.startsWith("/*")?"":n).split(Yr).forEach(n=>{if(n){const s=n.split(Qr);s.length>1&&(t[s[0].trim()]=s[1].trim())}}),t}function Bn(e){let t="";if(Z(e))t=e;else if(A(e))for(let n=0;n<e.length;n++){const s=Bn(e[n]);s&&(t+=s+" ")}else if(V(e))for(const n in e)e[n]&&(t+=n+" ");return t.trim()}const ti="itemscope,allowfullscreen,formnovalidate,ismap,nomodule,novalidate,playsinline,readonly",ni=On(ti);function Ls(e){return!!e||e===""}function si(e,t,n){if(e.length!==t.length)return!1;let s=!0;for(let r=0;s&&r<e.length;r++)s=Yt(e[r],t[r],n);return s}function os(e,t,n){if(e.size!==t.size)return!1;const s=Array.from(t),r=new Uint8Array(s.length);for(const i of e){let o=-1;for(let l=0;l<s.length;l++)if(!r[l]&&Yt(i,s[l],n)){o=l;break}if(o<0)return!1;r[o]=1}return!0}function ri(e,t,n){let s=Ze(e),r=Ze(t);if(s||r||(s=bn(e),r=bn(t),s||r))return s&&r?os(e,t,n):!1;const i=Object.keys(e).length,o=Object.keys(t).length;if(i!==o)return!1;for(const l in e){const c=e.hasOwnProperty(l),d=t.hasOwnProperty(l);if(c&&!d||!c&&d||!Yt(e[l],t[l],n))return!1}return String(e)===String(t)}function ls(e,t,n,s){n||(n=[new Map,new Map]);const[r,i]=n;if(r.has(e)||i.has(t))return r.get(e)===t&&i.get(t)===e;r.set(e,t),i.set(t,e);const o=s(e,t,n);return r.delete(e),i.delete(t),o}function Yt(e,t,n){if(e===t)return!0;let s=rs(e),r=rs(t);return s||r?s&&r?e.getTime()===t.getTime():!1:(s=Le(e),r=Le(t),s||r?e===t:(s=A(e),r=A(t),s||r?s&&r?ls(e,t,n,si):!1:(s=V(e),r=V(t),s||r?!s||!r?!1:ls(e,t,n,ri):String(e)===String(t))))}/**
* @vue/reactivity v3.5.44
* (c) 2018-present Yuxi (Evan) You and Vue contributors
* @license MIT
**/let Y;class ii{constructor(t=!1){this.detached=t,this._active=!0,this._on=0,this.effects=[],this.cleanups=[],this._isPaused=!1,this._warnOnRun=!0,this.__v_skip=!0,!t&&Y&&(Y.active?(this.parent=Y,this.index=(Y.scopes||(Y.scopes=[])).push(this)-1):(this._active=!1,this._warnOnRun=!1))}get active(){return this._active}pause(){if(this._active){this._isPaused=!0;let t,n;if(this.scopes){const s=this.scopes.slice();for(t=0,n=s.length;t<n;t++)s[t].pause()}for(t=0,n=this.effects.length;t<n;t++)this.effects[t].pause()}}resume(){if(this._active&&this._isPaused){this._isPaused=!1;let t,n;if(this.scopes){const r=this.scopes.slice();for(t=0,n=r.length;t<n;t++)r[t].resume()}const s=this.effects.slice();for(t=0,n=s.length;t<n;t++)s[t].resume()}}run(t){if(this._active){const n=Y;try{return Y=this,t()}finally{Y=n}}}on(){++this._on===1&&(this.prevScope=Y,Y=this)}off(){if(this._on>0&&--this._on===0){if(Y===this)Y=this.prevScope;else{let t=Y;for(;t;){if(t.prevScope===this){t.prevScope=this.prevScope;break}t=t.prevScope}}this.prevScope=void 0}}stop(t){if(this._active){this._active=!1;let n,s;for(n=0,s=this.effects.length;n<s;n++)this.effects[n].stop();for(this.effects.length=0,n=0,s=this.cleanups.length;n<s;n++)this.cleanups[n]();if(this.cleanups.length=0,this.scopes){const r=this.scopes.slice();for(n=0,s=r.length;n<s;n++)r[n].stop(!0);this.scopes.length=0}if(!this.detached&&this.parent&&!t){const r=this.parent.scopes.pop();r&&r!==this&&(this.parent.scopes[this.index]=r,r.index=this.index)}this.parent=void 0}}}function oi(){return Y}let U;const ln=new WeakSet;class Ns{constructor(t){this.fn=t,this.deps=void 0,this.depsTail=void 0,this.flags=5,this.next=void 0,this.cleanup=void 0,this.scheduler=void 0,Y&&(Y.active?Y.effects.push(this):this.flags&=-2)}pause(){this.flags|=64}resume(){this.flags&64&&(this.flags&=-65,ln.has(this)&&(ln.delete(this),this.trigger()))}notify(){this.flags&2&&!(this.flags&32)||this.flags&8||Us(this)}run(){if(!(this.flags&1))return this.fn();this.flags|=2,as(this),qs(this);const t=U,n=de;U=this,de=!0;try{return this.fn()}finally{Vs(this),U=t,de=n,this.flags&=-3}}stop(){if(this.flags&1){for(let t=this.deps;t;t=t.nextDep)Ln(t);this.deps=this.depsTail=void 0,as(this),this.onStop&&this.onStop(),this.flags&=-2}}trigger(){this.flags&64?ln.add(this):this.scheduler?this.scheduler():this.runIfDirty()}runIfDirty(){yn(this)&&this.run()}get dirty(){return yn(this)}}let js=0,ht,gt;function Us(e,t=!1){if(e.flags|=8,t){e.next=gt,gt=e;return}e.next=ht,ht=e}function Dn(){js++}function Fn(){if(--js>0)return;if(gt){let t=gt;for(gt=void 0;t;){const n=t.next;t.next=void 0,t.flags&=-9,t=n}}let e;for(;ht;){let t=ht;for(ht=void 0;t;){const n=t.next;if(t.next=void 0,t.flags&=-9,t.flags&1)try{t.trigger()}catch(s){e||(e=s)}t=n}}if(e)throw e}function qs(e){for(let t=e.deps;t;t=t.nextDep)t.version=-1,t.prevActiveLink=t.dep.activeLink,t.dep.activeLink=t}function Vs(e){let t,n=e.depsTail,s=n;for(;s;){const r=s.prevDep;s.version===-1?(s===n&&(n=r),Ln(s),li(s)):t=s,s.dep.activeLink=s.prevActiveLink,s.prevActiveLink=void 0,s=r}e.deps=t,e.depsTail=n}function yn(e){for(let t=e.deps;t;t=t.nextDep)if(t.dep.version!==t.version||t.dep.computed&&($s(t.dep.computed)||t.dep.version!==t.version))return!0;return!!e._dirty}function $s(e){if(e.flags&4&&!(e.flags&16)||(e.flags&=-17,e.globalVersion===yt)||(e.globalVersion=yt,!e.isSSR&&e.flags&128&&(!e.deps&&!e._dirty||!yn(e))))return;e.flags|=2;const t=e.dep,n=U,s=de;U=e,de=!0;try{qs(e);const r=e.fn(e._value);(t.version===0||Ae(r,e._value))&&(e.flags|=128,e._value=r,t.version++)}catch(r){throw t.version++,r}finally{U=n,de=s,Vs(e),e.flags&=-3}}function Ln(e,t=!1){const{dep:n,prevSub:s,nextSub:r}=e;if(s&&(s.nextSub=r,e.prevSub=void 0),r&&(r.prevSub=s,e.nextSub=void 0),n.subs===e&&(n.subs=s,!s&&n.computed)){n.computed.flags&=-5;for(let i=n.computed.deps;i;i=i.nextDep)Ln(i,!0)}!t&&!--n.sc&&n.map&&n.map.delete(n.key)}function li(e){const{prevDep:t,nextDep:n}=e;t&&(t.nextDep=n,e.prevDep=void 0),n&&(n.prevDep=t,e.nextDep=void 0)}let de=!0;const Ws=[];function Pe(){Ws.push(de),de=!1}function Te(){const e=Ws.pop();de=e===void 0?!0:e}function as(e){const{cleanup:t}=e;if(e.cleanup=void 0,t){const n=U;U=void 0;try{t()}finally{U=n}}}let yt=0;class ai{constructor(t,n){this.sub=t,this.dep=n,this.version=n.version,this.nextDep=this.prevDep=this.nextSub=this.prevSub=this.prevActiveLink=void 0}}class Ks{constructor(t){this.computed=t,this.version=0,this.activeLink=void 0,this.subs=void 0,this.map=void 0,this.key=void 0,this.sc=0,this.__v_skip=!0}track(t){if(!U||!de||U===this.computed)return;let n=this.activeLink;if(n===void 0||n.sub!==U)n=this.activeLink=new ai(U,this),U.deps?(n.prevDep=U.depsTail,U.depsTail.nextDep=n,U.depsTail=n):U.deps=U.depsTail=n,zs(n);else if(n.version===-1&&(n.version=this.version,n.nextDep)){const s=n.nextDep;s.prevDep=n.prevDep,n.prevDep&&(n.prevDep.nextDep=s),n.prevDep=U.depsTail,n.nextDep=void 0,U.depsTail.nextDep=n,U.depsTail=n,U.deps===n&&(U.deps=s)}return n}trigger(t){this.version++,yt++,this.notify(t)}notify(t){Dn();try{for(let n=this.subs;n;n=n.prevSub)n.sub.notify()&&n.sub.dep.notify()}finally{Fn()}}}function zs(e){if(e.dep.sc++,e.sub.flags&4){const t=e.dep.computed;if(t&&!e.dep.subs){t.flags|=20;for(let s=t.deps;s;s=s.nextDep)zs(s)}const n=e.dep.subs;n!==e&&(e.prevSub=n,n&&(n.nextSub=e)),e.dep.subs=e}}const xn=new WeakMap,Je=Symbol(""),_n=Symbol(""),xt=Symbol("");function Q(e,t,n){if(de&&U){let s=xn.get(e);s||xn.set(e,s=new Map);let r=s.get(n);r||(s.set(n,r=new Ks),r.map=s,r.key=n),r.track()}}function Oe(e,t,n,s,r,i){const o=xn.get(e);if(!o){yt++;return}const l=c=>{c&&c.trigger()};if(Dn(),t==="clear")o.forEach(l);else{const c=A(e),d=c&&Rn(n);if(c&&n==="length"){const f=Number(s);o.forEach((h,S)=>{(S==="length"||S===xt||!Le(S)&&S>=f)&&l(h)})}else switch((n!==void 0||o.has(void 0))&&l(o.get(n)),d&&l(o.get(xt)),t){case"add":c?d&&l(o.get("length")):(l(o.get(Je)),Ze(e)&&l(o.get(_n)));break;case"delete":c||(l(o.get(Je)),Ze(e)&&l(o.get(_n)));break;case"set":Ze(e)&&l(o.get(Je));break}}Fn()}function tt(e){const t=L(e);return t===e||(Q(t,"iterate",xt),Me(e))?t:Ne(e)?Ge(e)?t.map(n=>Xe(je(n))):t.map(Xe):t.map(je)}function Nn(e){return Q(e=L(e),"iterate",xt),e}function ye(e,t){return Ne(e)?Xe(Ge(e)?je(t):t):je(t)}const ci={__proto__:null,[Symbol.iterator](){return an(this,Symbol.iterator,e=>ye(this,e))},concat(...e){return tt(this).concat(...e.map(t=>A(t)?tt(t):t))},entries(){return an(this,"entries",e=>(e[1]=ye(this,e[1]),e))},every(e,t){return Ce(this,"every",e,t,void 0,arguments)},filter(e,t){return Ce(this,"filter",e,t,n=>n.map(s=>ye(this,s)),arguments)},find(e,t){return Ce(this,"find",e,t,n=>ye(this,n),arguments)},findIndex(e,t){return Ce(this,"findIndex",e,t,void 0,arguments)},findLast(e,t){return Ce(this,"findLast",e,t,n=>ye(this,n),arguments)},findLastIndex(e,t){return Ce(this,"findLastIndex",e,t,void 0,arguments)},forEach(e,t){return Ce(this,"forEach",e,t,void 0,arguments)},includes(...e){return cn(this,"includes",e)},indexOf(...e){return cn(this,"indexOf",e)},join(e){return tt(this).join(e)},lastIndexOf(...e){return cn(this,"lastIndexOf",e)},map(e,t){return Ce(this,"map",e,t,void 0,arguments)},pop(){return ct(this,"pop")},push(...e){return ct(this,"push",e)},reduce(e,...t){return us(this,"reduce",e,t)},reduceRight(e,...t){return us(this,"reduceRight",e,t)},shift(){return ct(this,"shift")},some(e,t){return Ce(this,"some",e,t,void 0,arguments)},splice(...e){return ct(this,"splice",e)},toReversed(){return tt(this).toReversed()},toSorted(e){return tt(this).toSorted(e)},toSpliced(...e){return tt(this).toSpliced(...e)},unshift(...e){return ct(this,"unshift",e)},values(){return an(this,"values",e=>ye(this,e))}};function an(e,t,n){const s=Nn(e),r=s[t],i=r.call(s);if(s!==e&&!Me(e)){if(i[Symbol.toStringTag]==="Array Iterator"){const o=Object.create(Object.getPrototypeOf(i));return o.next=()=>cs(i.next(),n),r!==Zs[t]&&Object.defineProperties(o,{return:{get(){const l=i.return;return typeof l=="function"?l.bind(i):l}},throw:{get(){const l=i.throw;return typeof l=="function"?l.bind(i):l}}}),o}i._next=i.next,i.next=()=>cs(i._next(),n)}return i}function cs(e,t){return e.done||(e.value=t(e.value)),e}const Zs=Array.prototype;function Ce(e,t,n,s,r,i){const o=Nn(e),l=o!==e&&!Me(e),c=o[t];if(c!==Zs[t]){const h=c.apply(e,i);return l?je(h):h}let d=n;o!==e&&(l?d=function(h,S){return n.call(this,ye(e,h),S,e)}:n.length>2&&(d=function(h,S){return n.call(this,h,S,e)}));const f=c.call(o,d,s);return l&&r?r(f):f}function us(e,t,n,s){const r=Nn(e),i=r!==e&&!Me(e);let o=n,l=!1;r!==e&&(i?(l=s.length===0,o=function(d,f,h){return l&&(l=!1,d=ye(e,d)),n.call(this,d,ye(e,f),h,e)}):n.length>3&&(o=function(d,f,h){return n.call(this,d,f,h,e)}));const c=r[t](o,...s);return l?ye(e,c):c}function cn(e,t,n){const s=L(e);Q(s,"iterate",xt);const r=s[t](...n);return(r===-1||r===!1)&&Vn(n[0])?(n[0]=L(n[0]),s[t](...n)):r}function ct(e,t,n=[]){Pe(),Dn();const s=L(e)[t].apply(e,n);return Fn(),Te(),s}const ui=On("__proto__,__v_isRef,__isVue"),Js=new Set(Object.getOwnPropertyNames(Symbol).filter(e=>e!=="arguments"&&e!=="caller").map(e=>Symbol[e]).filter(Le));function fi(e){Le(e)||(e=String(e));const t=L(this);return Q(t,"has",e),t.hasOwnProperty(e)}class Gs{constructor(t=!1,n=!1){this._isReadonly=t,this._isShallow=n}get(t,n,s){if(n==="__v_skip")return t.__v_skip;const r=this._isReadonly,i=this._isShallow;if(n==="__v_isReactive")return!r;if(n==="__v_isReadonly")return r;if(n==="__v_isShallow")return i;if(n==="__v_raw")return s===(r?i?_i:er:i?Xs:Qs).get(t)||Object.getPrototypeOf(t)===Object.getPrototypeOf(s)?t:void 0;const o=A(t);if(!r){let c;if(o&&(c=ci[n]))return c;if(n==="hasOwnProperty")return fi}const l=Reflect.get(t,n,re(t)?t:s);if((Le(n)?Js.has(n):ui(n))||(r||Q(t,"get",n),i))return l;if(re(l)){const c=o&&Rn(n)?l:l.value;return r&&V(c)?Sn(c):c}return V(l)?r?Sn(l):Un(l):l}}class Ys extends Gs{constructor(t=!1){super(!1,t)}set(t,n,s,r){let i=t[n];const o=A(t)&&Rn(n);if(!this._isShallow){const d=Ne(i);if(!Me(s)&&!Ne(s)&&(i=L(i),s=L(s)),!o&&re(i)&&!re(s))return d||(i.value=s),!0}const l=o?Number(n)<t.length:H(t,n),c=Reflect.set(t,n,s,re(t)?t:r);return t===L(r)&&c&&(l?Ae(s,i)&&Oe(t,"set",n,s):Oe(t,"add",n,s)),c}deleteProperty(t,n){const s=H(t,n);t[n];const r=Reflect.deleteProperty(t,n);return r&&s&&Oe(t,"delete",n,void 0),r}has(t,n){const s=Reflect.has(t,n);return(!Le(n)||!Js.has(n))&&Q(t,"has",n),s}ownKeys(t){return Q(t,"iterate",A(t)?"length":Je),Reflect.ownKeys(t)}}class di extends Gs{constructor(t=!1){super(!0,t)}set(t,n){return!0}deleteProperty(t,n){return!0}}const pi=new Ys,hi=new di,gi=new Ys(!0);const wn=e=>e,Rt=e=>Reflect.getPrototypeOf(e);function vi(e,t,n){return function(...s){const r=this.__v_raw,i=L(r),o=Ze(i),l=e==="entries"||e===Symbol.iterator&&o,c=e==="keys"&&o,d=r[e](...s),f=n?wn:t?Xe:je;return!t&&Q(i,"iterate",c?_n:Je),X(Object.create(d),{next(){const{value:h,done:S}=d.next();return S?{value:h,done:S}:{value:l?[f(h[0]),f(h[1])]:f(h),done:S}}})}}function Ht(e){return function(...t){return e==="delete"?!1:e==="clear"?void 0:this}}function mi(e,t){const n={get(r){const i=this.__v_raw,o=L(i),l=L(r);e||(Ae(r,l)&&Q(o,"get",r),Q(o,"get",l));const{has:c}=Rt(o),d=t?wn:e?Xe:je;if(c.call(o,r))return d(i.get(r));if(c.call(o,l))return d(i.get(l));i!==o&&i.get(r)},get size(){const r=this.__v_raw;return!e&&Q(L(r),"iterate",Je),r.size},has(r){const i=this.__v_raw,o=L(i),l=L(r);return e||(Ae(r,l)&&Q(o,"has",r),Q(o,"has",l)),r===l?i.has(r):i.has(r)||i.has(l)},forEach(r,i){const o=this,l=o.__v_raw,c=L(l),d=t?wn:e?Xe:je;return!e&&Q(c,"iterate",Je),l.forEach((f,h)=>r.call(i,d(f),d(h),o))}};return X(n,e?{add:Ht("add"),set:Ht("set"),delete:Ht("delete"),clear:Ht("clear")}:{add(r){const i=L(this),o=Rt(i),l=L(r),c=!t&&!Me(r)&&!Ne(r)?l:r;return o.has.call(i,c)||Ae(r,c)&&o.has.call(i,r)||Ae(l,c)&&o.has.call(i,l)||(i.add(c),Oe(i,"add",c,c)),this},set(r,i){!t&&!Me(i)&&!Ne(i)&&(i=L(i));const o=L(this),{has:l,get:c}=Rt(o);let d=l.call(o,r);d||(r=L(r),d=l.call(o,r));const f=c.call(o,r);return o.set(r,i),d?Ae(i,f)&&Oe(o,"set",r,i):Oe(o,"add",r,i),this},delete(r){const i=L(this),{has:o,get:l}=Rt(i);let c=o.call(i,r);c||(r=L(r),c=o.call(i,r)),l&&l.call(i,r);const d=i.delete(r);return c&&Oe(i,"delete",r,void 0),d},clear(){const r=L(this),i=r.size!==0,o=r.clear();return i&&Oe(r,"clear",void 0,void 0),o}}),["keys","values","entries",Symbol.iterator].forEach(r=>{n[r]=vi(r,e,t)}),n}function jn(e,t){const n=mi(e,t);return(s,r,i)=>r==="__v_isReactive"?!e:r==="__v_isReadonly"?e:r==="__v_isShallow"?t:r==="__v_raw"?s:Reflect.get(H(n,r)&&r in s?n:s,r,i)}const bi={get:jn(!1,!1)},yi={get:jn(!1,!0)},xi={get:jn(!0,!1)};const Qs=new WeakMap,Xs=new WeakMap,er=new WeakMap,_i=new WeakMap;function wi(e){switch(e){case"Object":case"Array":return 1;case"Map":case"Set":case"WeakMap":case"WeakSet":return 2;default:return 0}}function Un(e){return Ne(e)?e:qn(e,!1,pi,bi,Qs)}function Si(e){return qn(e,!1,gi,yi,Xs)}function Sn(e){return qn(e,!0,hi,xi,er)}function qn(e,t,n,s,r){if(!V(e)||e.__v_raw&&!(t&&e.__v_isReactive)||e.__v_skip||!Object.isExtensible(e))return e;const i=r.get(e);if(i)return i;const o=wi(Kr(e));if(o===0)return e;const l=new Proxy(e,o===2?s:n);return r.set(e,l),l}function Ge(e){return Ne(e)?Ge(e.__v_raw):!!(e&&e.__v_isReactive)}function Ne(e){return!!(e&&e.__v_isReadonly)}function Me(e){return!!(e&&e.__v_isShallow)}function Vn(e){return e?!!e.__v_raw:!1}function L(e){const t=e&&e.__v_raw;return t?L(t):e}function Mi(e){return!H(e,"__v_skip")&&Object.isExtensible(e)&&Fs(e,"__v_skip",!0),e}const je=e=>V(e)?Un(e):e,Xe=e=>V(e)?Sn(e):e;function re(e){return e?e.__v_isRef===!0:!1}function tr(e){return re(e)?e.value:e}const Pi={get:(e,t,n)=>t==="__v_raw"?e:tr(Reflect.get(e,t,n)),set:(e,t,n,s)=>{const r=e[t];return re(r)&&!re(n)?(r.value=n,!0):Reflect.set(e,t,n,s)}};function nr(e){return Ge(e)?e:new Proxy(e,Pi)}class Ti{constructor(t,n,s){this.fn=t,this.setter=n,this._value=void 0,this.dep=new Ks(this),this.__v_isRef=!0,this.deps=void 0,this.depsTail=void 0,this.flags=16,this.globalVersion=yt-1,this.next=void 0,this.effect=this,this.__v_isReadonly=!n,this.isSSR=s}notify(){if(this.flags|=16,!(this.flags&8)&&U!==this)return Us(this,!0),!0}get value(){const t=this.dep.track();return $s(this),t&&(t.version=this.dep.version),this._value}set value(t){this.setter&&this.setter(t)}}function Ci(e,t,n=!1){let s,r;return O(e)?s=e:(s=e.get,r=e.set),new Ti(s,r,n)}const Bt={},Nt=new WeakMap;let Ke;function ki(e,t=!1,n=Ke){if(n){let s=Nt.get(n);s||Nt.set(n,s=[]),s.push(e)}}function Ei(e,t,n=q){const{immediate:s,deep:r,once:i,scheduler:o,augmentJob:l,call:c}=n,d=C=>r?C:Me(C)||r===!1||r===0?Fe(C,1):Fe(C);let f,h,S,M,B=!1,E=!1;if(re(e)?(h=()=>e.value,B=Me(e)):Ge(e)?(h=()=>d(e),B=!0):A(e)?(E=!0,B=e.some(C=>Ge(C)||Me(C)),h=()=>e.map(C=>{if(re(C))return C.value;if(Ge(C))return d(C);if(O(C))return c?c(C,2):C()})):O(e)?t?h=c?()=>c(e,2):e:h=()=>{if(S){Pe();try{S()}finally{Te()}}const C=Ke;Ke=f;try{return c?c(e,3,[M]):e(M)}finally{Ke=C}}:h=Se,t&&r){const C=h,J=r===!0?1/0:r;h=()=>Fe(C(),J)}const K=oi(),$=()=>{f.stop(),K&&K.active&&In(K.effects,f)};if(i&&t){const C=t;t=(...J)=>{try{return C(...J)}finally{$()}}}let R=E?new Array(e.length).fill(Bt):Bt;const D=C=>{if(!(!(f.flags&1)||!f.dirty&&!C))if(t){const J=f.run();if(C||r||B||(E?J.some((He,he)=>Ae(He,R[he])):Ae(J,R))){const He=Ke;Pe();try{S&&S(),Ke=f;const he=[J,R===Bt?void 0:E&&R[0]===Bt?[]:R,M];R=J,c?c(t,3,he):t(...he)}finally{Ke=He,Te()}}}else f.run()};return l&&l(D),f=new Ns(h),f.scheduler=o?()=>o(D,!1):D,M=C=>ki(C,!1,f),S=f.onStop=()=>{const C=Nt.get(f);if(C){if(c)c(C,4);else for(const J of C)J();Nt.delete(f)}},t?s?D(!0):R=f.run():o?o(D.bind(null,!0),!0):f.run(),$.pause=f.pause.bind(f),$.resume=f.resume.bind(f),$.stop=$,$}function Fe(e,t=1/0,n){if(t<=0||!V(e)||e.__v_skip||(n=n||new Map,(n.get(e)||0)>=t))return e;if(n.set(e,t),t--,re(e))Fe(e.value,t,n);else if(A(e))for(let s=0;s<e.length;s++)Fe(e[s],t,n);else if(bn(e)||Ze(e))e.forEach(s=>{Fe(s,t,n)});else if(zr(e)){for(const s in e)Fe(e[s],t,n);for(const s of Object.getOwnPropertySymbols(e))Object.prototype.propertyIsEnumerable.call(e,s)&&Fe(e[s],t,n)}return e}/**
* @vue/runtime-core v3.5.44
* (c) 2018-present Yuxi (Evan) You and Vue contributors
* @license MIT
**/function Tt(e,t,n,s){try{return s?e(...s):e()}catch(r){Qt(r,t,n)}}function pe(e,t,n,s){if(O(e)){const r=Tt(e,t,n,s);return r&&Bs(r)&&r.catch(i=>{Qt(i,t,n)}),r}if(A(e)){const r=[];for(let i=0;i<e.length;i++)r.push(pe(e[i],t,n,s));return r}}function Qt(e,t,n,s=!0){const r=t?t.vnode:null,{errorHandler:i,throwUnhandledErrorInProduction:o}=t&&t.appContext.config||q;if(t){let l=t.parent;const c=t.proxy,d=`https://vuejs.org/error-reference/#runtime-${n}`;for(;l;){const f=l.ec;if(f){for(let h=0;h<f.length;h++)if(f[h](e,c,d)===!1)return}l=l.parent}if(i){Pe(),Tt(i,null,10,[e,c,d]),Te();return}}Ai(e,n,r,s,o)}function Ai(e,t,n,s=!0,r=!1){if(r)throw e;console.error(e)}const ne=[];let ce=-1;const xe=[];let De=null,nt=0;const sr=Promise.resolve();let jt=null;function Oi(e){const t=jt||sr;return e?t.then(this?e.bind(this):e):t}function Ii(e){let t=ce+1,n=ne.length;for(;t<n;){const s=t+n>>>1,r=ne[s],i=_t(r);i<e||i===e&&r.flags&2?t=s+1:n=s}return t}function $n(e){if(!(e.flags&1)){const t=_t(e),n=ne[ne.length-1];!n||!(e.flags&2)&&t>=_t(n)?ne.push(e):ne.splice(Ii(t),0,e),e.flags|=1,rr()}}function rr(){jt||(jt=sr.then(lr))}function Ri(e){if(!A(e))De&&e.id===-1?De.splice(nt+1,0,e):e.flags&1||(xe.push(e),e.flags|=1);else for(let t=0;t<e.length;t++)xe.push(e[t]);rr()}function ir(e,t,n,s=ce+1){for(;s<ne.length;s++){const r=ne[s];if(r&&r.flags&2){if(e&&r.id!==e.uid||t!==void 0&&!(r.id>=t))continue;ne.splice(s,1),s=e?s-1:ce,r.flags&4&&(r.flags&=-2),r(),r.flags&4||(r.flags&=-2)}}}function or(e,t,n=0){if(xe.length){let s=xe,r=0;if(t){s=[];for(let o=0;o<xe.length;o++){const l=xe[o];(l.i!==void 0?!l.i||l.i.uid<n:t.has(l))?xe[r++]=l:s.push(l)}}const i=[...new Set(s)].sort((o,l)=>_t(o)-_t(l));if(xe.length=r,De){for(let o=0;o<i.length;o++)De.push(i[o]);return}for(De=i,nt=0;nt<De.length;nt++){const o=De[nt];o.flags&4&&(o.flags&=-2),o.flags&8||o(),o.flags&=-2}De=null,nt=0}}let un=!1;function Hi(e,t){if(un){e();return}const n=t===void 0?void 0:new Set(xe);e(),un=!0;try{ir(void 0,t),or(void 0,n,t)}finally{un=!1}}const _t=e=>e.id==null?e.flags&2?-1:1/0:e.id;function lr(e){try{for(ce=0;ce<ne.length;ce++){const t=ne[ce];t&&!(t.flags&8)&&(t.flags&4&&(t.flags&=-2),Tt(t,t.i,t.i?15:14),t.flags&4||(t.flags&=-2))}}finally{for(;ce<ne.length;ce++){const t=ne[ce];t&&(t.flags&=-2)}ce=-1,ne.length=0,or(),jt=null,(ne.length||xe.length)&&lr()}}let we=null,ar=null;function Ut(e){const t=we;return we=e,ar=e&&e.type.__scopeId||null,t}function Bi(e,t=we,n){if(!t||e._n)return e;const s=(...r)=>{s._d&&_s(-1);const i=Ut(t),o=Ye.length;let l;try{l=e(...r)}finally{for(let c=Ye.length;c>o;c--)Rr();Ut(i),s._d&&_s(1)}return l};return s._n=!0,s._c=!0,s._d=!0,s}function $e(e,t,n,s){const r=e.dirs,i=t&&t.dirs;for(let o=0;o<r.length;o++){const l=r[o];i&&(l.oldValue=i[o].value);let c=l.dir[s];c&&(Pe(),pe(c,n,8,[e.el,l,e,t]),Te())}}function Di(e,t){if(se){let n=se.provides;const s=se.parent&&se.parent.provides;s===n&&(n=se.provides=Object.create(s)),n[e]=t}}function Ft(e,t,n=!1){const s=Fo();if(s||st){let r=st?st._context.provides:s?s.parent==null||s.ce?s.vnode.appContext&&s.vnode.appContext.provides:s.parent.provides:void 0;if(r&&e in r)return r[e];if(arguments.length>1)return n&&O(t)?t.call(s&&s.proxy):t}}const Fi=Symbol.for("v-scx"),Li=()=>Ft(Fi);function fn(e,t,n){return cr(e,t,n)}function cr(e,t,n=q){const{immediate:s,deep:r,flush:i,once:o}=n,l=X({},n),c=t&&s||!t&&i!=="post";let d;if(Mt){if(i==="sync"){const M=Li();d=M.__watcherHandles||(M.__watcherHandles=[])}else if(!c){const M=()=>{};return M.stop=Se,M.resume=Se,M.pause=Se,M}}const f=se;l.call=(M,B,E)=>pe(M,f,B,E);let h=!1;i==="post"?l.scheduler=M=>{M.i=f,ie(M,f&&f.suspense)}:i!=="sync"&&(h=!0,l.scheduler=(M,B)=>{B?M():$n(M)}),l.augmentJob=M=>{t&&(M.flags|=4),h&&(M.flags|=2,f&&(M.id=f.uid,M.i=f))};const S=Ei(e,t,l);return Mt&&(d?d.push(S):c&&S()),S}function Ni(e,t,n){const s=this.proxy,r=Z(e)?e.includes(".")?ur(s,e):()=>s[e]:e.bind(s,s);let i;O(t)?i=t:(i=t.handler,n=t);const o=Ct(this),l=cr(r,i.bind(s),n);return o(),l}function ur(e,t){const n=t.split(".");return()=>{let s=e;for(let r=0;r<n.length&&s;r++)s=s[n[r]];return s}}const ji=Symbol("_vte"),Xt=e=>e.__isTeleport,dn=Symbol("_leaveCb");function Ui(e){let t=e[0];if(e.length>1){for(const n of e)if(n.type!==Ie){t=n;break}}return t}function fr(e){if(!Wn(e))return Xt(e.type)&&e.children?Ui(e.children):e;if(e.component)return e.component.subTree;const{shapeFlag:t,children:n}=e;if(n){if(t&16)return n[0];if(t&32&&O(n.default))return n.default()}}function qt(e,t){if(e.shapeFlag&6&&e.component){e.transition=t;const n=e.component.subTree;qt(Xt(n.type)&&fr(n)||n,t)}else if(e.shapeFlag&128)e.ssContent.transition=t.clone(e.ssContent),e.ssFallback.transition=t.clone(e.ssFallback);else if(e.transition=t,e.type===ue&&A(e.children)){const n=xr(e.children,!1);n&&qt(n,t)}}function Mn(e){if(e.component)return Mn(e.component.subTree);if(e.type===ue){const t=A(e.children)&&xr(e.children,!1);return t?Mn(t):void 0}if(e.type!==Ie)return e}function dr(e){e.ids=[e.ids[0]+e.ids[2]+++"-",0,0]}function fs(e,t){let n;return!!((n=Object.getOwnPropertyDescriptor(e,t))&&!n.configurable)}const Vt=new WeakMap;function vt(e,t,n,s,r=!1){if(A(e)){e.forEach((E,K)=>vt(E,t&&(A(t)?t[K]:t),n,s,r));return}if(mt(s)&&!r){s.shapeFlag&512&&s.type.__asyncResolved&&s.component.subTree.component&&vt(e,t,n,s.component.subTree);return}const i=s.shapeFlag&4?Jn(s.component):s.el,o=r?null:i,{i:l,r:c}=e,d=t&&t.r,f=l.refs===q?l.refs={}:l.refs,h=l.setupState,S=L(h),M=h===q?Hs:E=>fs(f,E)?!1:H(S,E),B=(E,K)=>!(K&&fs(f,K));if(d!=null&&d!==c){if(ds(t),Z(d))f[d]=null,M(d)&&(h[d]=null);else if(re(d)){const E=t;B(d,E.k)&&(d.value=null),E.k&&(f[E.k]=null)}}if(O(c))Tt(c,l,12,[o,f]);else{const E=Z(c),K=re(c);if(E||K){const $=()=>{if(e.f){const R=E?M(c)?h[c]:f[c]:B()||!e.k?c.value:f[e.k];if(r)A(R)&&In(R,i);else if(A(R))R.includes(i)||R.push(i);else if(E)f[c]=[i],M(c)&&(h[c]=f[c]);else{const D=[i];B(c,e.k)&&(c.value=D),e.k&&(f[e.k]=D)}}else E?(f[c]=o,M(c)&&(h[c]=o)):K&&(B(c,e.k)&&(c.value=o),e.k&&(f[e.k]=o))};if(o){const R=()=>{$(),Vt.delete(e)};R.id=-1,Vt.set(e,R),ie(R,n)}else ds(e),$()}}}function ds(e){const t=Vt.get(e);t&&(t.flags|=8,Vt.delete(e))}Gt().requestIdleCallback;Gt().cancelIdleCallback;const mt=e=>!!e.type.__asyncLoader,Wn=e=>e.type.__isKeepAlive;function qi(e,t){pr(e,"a",t)}function Vi(e,t){pr(e,"da",t)}function pr(e,t,n=se){const s=e.__wdc||(e.__wdc=()=>{let r=n;for(;r;){if(r.isDeactivated)return;r=r.parent}return e()});if(en(t,s,n),n){let r=n.parent;for(;r&&r.parent;)Wn(r.parent.vnode)&&$i(s,t,n,r),r=r.parent}}function $i(e,t,n,s){const r=en(t,e,s,!0);gr(()=>{In(s[t],r)},n)}function en(e,t,n=se,s=!1){if(n){const r=n[e]||(n[e]=[]),i=t.__weh||(t.__weh=(...o)=>{Pe();const l=Ct(n),c=pe(t,n,e,o);return l(),Te(),c});return s?r.unshift(i):r.push(i),i}}const Re=e=>(t,n=se)=>{(!Mt||e==="sp")&&en(e,(...s)=>t(...s),n)},Wi=Re("bm"),hr=Re("m"),Ki=Re("bu"),zi=Re("u"),Zi=Re("bum"),gr=Re("um"),Ji=Re("sp"),Gi=Re("rtg"),Yi=Re("rtc");function Qi(e,t=se){en("ec",e,t)}const Xi=Symbol.for("v-ndc"),Pn=e=>e?Fr(e)?Jn(e):Pn(e.parent):null,bt=X(Object.create(null),{$:e=>e,$el:e=>e.vnode.el,$data:e=>e.data,$props:e=>e.props,$attrs:e=>e.attrs,$slots:e=>e.slots,$refs:e=>e.refs,$parent:e=>Pn(e.parent),$root:e=>Pn(e.root),$host:e=>e.ce,$emit:e=>e.emit,$options:e=>mr(e),$forceUpdate:e=>e.f||(e.f=()=>{$n(e.update)}),$nextTick:e=>e.n||(e.n=Oi.bind(e.proxy)),$watch:e=>Ni.bind(e)}),pn=(e,t)=>e!==q&&!e.__isScriptSetup&&H(e,t),eo={get({_:e},t){if(t==="__v_skip")return!0;const{ctx:n,setupState:s,data:r,props:i,accessCache:o,type:l,appContext:c}=e;if(t[0]!=="$"){const S=o[t];if(S!==void 0)switch(S){case 1:return s[t];case 2:return r[t];case 4:return n[t];case 3:return i[t]}else{if(pn(s,t))return o[t]=1,s[t];if(r!==q&&H(r,t))return o[t]=2,r[t];if(H(i,t))return o[t]=3,i[t];if(n!==q&&H(n,t))return o[t]=4,n[t];Tn&&(o[t]=0)}}const d=bt[t];let f,h;if(d)return t==="$attrs"&&Q(e.attrs,"get",""),d(e);if((f=l.__cssModules)&&(f=f[t]))return f;if(n!==q&&H(n,t))return o[t]=4,n[t];if(h=c.config.globalProperties,H(h,t))return h[t]},set({_:e},t,n){const{data:s,setupState:r,ctx:i}=e;return pn(r,t)?(r[t]=n,!0):s!==q&&H(s,t)?(s[t]=n,!0):H(e.props,t)||t[0]==="$"&&t.slice(1)in e?!1:(i[t]=n,!0)},has({_:{data:e,setupState:t,accessCache:n,ctx:s,appContext:r,props:i,type:o}},l){let c;return!!(n[l]||e!==q&&l[0]!=="$"&&H(e,l)||pn(t,l)||H(i,l)||H(s,l)||H(bt,l)||H(r.config.globalProperties,l)||(c=o.__cssModules)&&c[l])},defineProperty(e,t,n){return n.get!=null?e._.accessCache[t]=0:H(n,"value")&&this.set(e,t,n.value,null),Reflect.defineProperty(e,t,n)}};function ps(e){return A(e)?e.reduce((t,n)=>(t[n]=null,t),{}):e}let Tn=!0;function to(e){const t=mr(e),n=e.proxy,s=e.ctx;Tn=!1,t.beforeCreate&&hs(t.beforeCreate,e,"bc");const{data:r,computed:i,methods:o,watch:l,provide:c,inject:d,created:f,beforeMount:h,mounted:S,beforeUpdate:M,updated:B,activated:E,deactivated:K,beforeDestroy:$,beforeUnmount:R,destroyed:D,unmounted:C,render:J,renderTracked:He,renderTriggered:he,errorCaptured:Be,serverPrefetch:kt,expose:Ue,inheritAttrs:it,components:Et,directives:At,filters:sn}=t;if(d&&no(d,s,null),o)for(const W in o){const j=o[W];O(j)&&(s[W]=j.bind(n))}if(r){const W=r.call(n,n);V(W)&&(e.data=Un(W))}if(Tn=!0,i)for(const W in i){const j=i[W],qe=O(j)?j.bind(n,n):O(j.get)?j.get.bind(n,n):Se,Ot=!O(j)&&O(j.set)?j.set.bind(n):Se,Ve=Vo({get:qe,set:Ot});Object.defineProperty(s,W,{enumerable:!0,configurable:!0,get:()=>Ve.value,set:ae=>Ve.value=ae})}if(l)for(const W in l)vr(l[W],s,n,W);if(c){const W=O(c)?c.call(n):c;Reflect.ownKeys(W).forEach(j=>{Di(j,W[j])})}f&&hs(f,e,"c");function ee(W,j){A(j)?j.forEach(qe=>W(qe.bind(n))):j&&W(j.bind(n))}if(ee(Wi,h),ee(hr,S),ee(Ki,M),ee(zi,B),ee(qi,E),ee(Vi,K),ee(Qi,Be),ee(Yi,He),ee(Gi,he),ee(Zi,R),ee(gr,C),ee(Ji,kt),A(Ue))if(Ue.length){const W=e.exposed||(e.exposed={});Ue.forEach(j=>{Object.defineProperty(W,j,{get:()=>n[j],set:qe=>n[j]=qe,enumerable:!0})})}else e.exposed||(e.exposed={});J&&e.render===Se&&(e.render=J),it!=null&&(e.inheritAttrs=it),Et&&(e.components=Et),At&&(e.directives=At),kt&&dr(e)}function no(e,t,n=Se){A(e)&&(e=Cn(e));for(const s in e){const r=e[s];let i;V(r)?"default"in r?i=Ft(r.from||s,r.default,!0):i=Ft(r.from||s):i=Ft(r),re(i)?Object.defineProperty(t,s,{enumerable:!0,configurable:!0,get:()=>i.value,set:o=>i.value=o}):t[s]=i}}function hs(e,t,n){pe(A(e)?e.map(s=>s.bind(t.proxy)):e.bind(t.proxy),t,n)}function vr(e,t,n,s){let r=s.includes(".")?ur(n,s):()=>n[s];if(Z(e)){const i=t[e];O(i)&&fn(r,i)}else if(O(e))fn(r,e.bind(n));else if(V(e))if(A(e))e.forEach(i=>vr(i,t,n,s));else{const i=O(e.handler)?e.handler.bind(n):t[e.handler];O(i)&&fn(r,i,e)}}function mr(e){const t=e.type,{mixins:n,extends:s}=t,{mixins:r,optionsCache:i,config:{optionMergeStrategies:o}}=e.appContext,l=i.get(t);let c;return l?c=l:!r.length&&!n&&!s?c=t:(c={},r.length&&r.forEach(d=>$t(c,d,o,!0)),$t(c,t,o)),V(t)&&i.set(t,c),c}function $t(e,t,n,s=!1){const{mixins:r,extends:i}=t;i&&$t(e,i,n,!0),r&&r.forEach(o=>$t(e,o,n,!0));for(const o in t)if(!(s&&o==="expose")){const l=so[o]||n&&n[o];e[o]=l?l(e[o],t[o]):t[o]}return e}const so={data:gs,props:vs,emits:vs,methods:ft,computed:ft,beforeCreate:te,created:te,beforeMount:te,mounted:te,beforeUpdate:te,updated:te,beforeDestroy:te,beforeUnmount:te,destroyed:te,unmounted:te,activated:te,deactivated:te,errorCaptured:te,serverPrefetch:te,components:ft,directives:ft,watch:io,provide:gs,inject:ro};function gs(e,t){return t?e?function(){return X(O(e)?e.call(this,this):e,O(t)?t.call(this,this):t)}:t:e}function ro(e,t){return ft(Cn(e),Cn(t))}function Cn(e){if(A(e)){const t={};for(let n=0;n<e.length;n++)t[e[n]]=e[n];return t}return e}function te(e,t){return e?[...new Set([].concat(e,t))]:t}function ft(e,t){return e?X(Object.create(null),e,t):t}function vs(e,t){return e?A(e)&&A(t)?[...new Set([...e,...t])]:X(Object.create(null),ps(e),ps(t??{})):t}function io(e,t){if(!e)return t;if(!t)return e;const n=X(Object.create(null),e);for(const s in t)n[s]=te(e[s],t[s]);return n}function br(){return{app:null,config:{isNativeTag:Hs,performance:!1,globalProperties:{},optionMergeStrategies:{},errorHandler:void 0,warnHandler:void 0,compilerOptions:{}},mixins:[],components:{},directives:{},provides:Object.create(null),optionsCache:new WeakMap,propsCache:new WeakMap,emitsCache:new WeakMap}}let oo=0;function lo(e,t){return function(s,r=null){O(s)||(s=X({},s)),r!=null&&!V(r)&&(r=null);const i=br(),o=new WeakSet,l=[];let c=!1;const d=i.app={_uid:oo++,_component:s,_props:r,_container:null,_context:i,_instance:null,version:$o,get config(){return i.config},set config(f){},use(f,...h){return o.has(f)||(f&&O(f.install)?(o.add(f),f.install(d,...h)):O(f)&&(o.add(f),f(d,...h))),d},mixin(f){return i.mixins.includes(f)||i.mixins.push(f),d},component(f,h){return h?(i.components[f]=h,d):i.components[f]},directive(f,h){return h?(i.directives[f]=h,d):i.directives[f]},mount(f,h,S){if(!c){const M=d._ceVNode||Qe(s,r);return M.appContext=i,S===!0?S="svg":S===!1&&(S=void 0),e(M,f,S),c=!0,d._container=f,f.__vue_app__=d,Jn(M.component)}},onUnmount(f){l.push(f)},unmount(){c&&(pe(l,d._instance,16),e(null,d._container),delete d._container.__vue_app__)},provide(f,h){return i.provides[f]=h,d},runWithContext(f){const h=st;st=d;try{return f()}finally{st=h}}};return d}}let st=null;const ao=(e,t)=>t==="modelValue"||t==="model-value"?e.modelModifiers:e[`${t}Modifiers`]||e[`${fe(t)}Modifiers`]||e[`${et(t)}Modifiers`];function co(e,t,...n){if(e.isUnmounted)return;const s=e.vnode.props||q;let r=n;const i=t.startsWith("update:"),o=i&&ao(s,t.slice(7));o&&(o.trim&&(r=n.map(f=>Z(f)?f.trim():f)),o.number&&(r=r.map(Gr)));let l,c=s[l=rn(t)]||s[l=rn(fe(t))];!c&&i&&(c=s[l=rn(et(t))]),c&&pe(c,e,6,r);const d=s[l+"Once"];if(d){if(!e.emitted)e.emitted={};else if(e.emitted[l])return;e.emitted[l]=!0,pe(d,e,6,r)}}const uo=new WeakMap;function yr(e,t,n=!1){const s=n?uo:t.emitsCache,r=s.get(e);if(r!==void 0)return r;const i=e.emits;let o={},l=!1;if(!O(e)){const c=d=>{const f=yr(d,t,!0);f&&(l=!0,X(o,f))};!n&&t.mixins.length&&t.mixins.forEach(c),e.extends&&c(e.extends),e.mixins&&e.mixins.forEach(c)}return!i&&!l?(V(e)&&s.set(e,null),null):(A(i)?i.forEach(c=>o[c]=null):X(o,i),V(e)&&s.set(e,o),o)}function tn(e,t){return!e||!zt(t)?!1:(t=t.slice(2),t=t==="Once"?t:t.replace(/Once$/,""),H(e,t[0].toLowerCase()+t.slice(1))||H(e,et(t))||H(e,t))}function ms(e){const{type:t,vnode:n,proxy:s,withProxy:r,propsOptions:[i],slots:o,attrs:l,emit:c,render:d,renderCache:f,props:h,data:S,setupState:M,ctx:B,inheritAttrs:E}=e,K=Ut(e);let $,R;try{if(n.shapeFlag&4){const C=r||s,J=C;$=_e(d.call(J,C,f,h,M,S,B)),R=l}else{const C=t;$=_e(C.length>1?C(h,{attrs:l,slots:o,emit:c}):C(h,null)),R=t.props?l:fo(l)}}catch(C){Ye.length=0,Qt(C,e,1),$=Qe(Ie)}let D=$;if(R&&E!==!1){const C=Object.keys(R),{shapeFlag:J}=D;C.length&&J&7&&(i&&C.some(Zt)&&(R=po(R,i)),D=rt(D,R,!1,!0))}if(n.dirs&&(D=rt(D,null,!1,!0),D.dirs=D.dirs?D.dirs.concat(n.dirs):n.dirs),n.transition){const C=Xt(D.type)&&fr(D)||D;qt(C,n.transition)}return $=D,Ut(K),$}function xr(e,t=!0){let n;for(let s=0;s<e.length;s++){const r=e[s];if(Zn(r)){if(r.type!==Ie||r.children==="v-if"){if(n)return;n=r}}else return}return n}const fo=e=>{let t;for(const n in e)(n==="class"||n==="style"||zt(n))&&((t||(t={}))[n]=e[n]);return t},po=(e,t)=>{const n={};for(const s in e)(!Zt(s)||!(s.slice(9)in t))&&(n[s]=e[s]);return n};function ho(e,t,n){const{props:s,children:r,component:i}=e,{props:o,children:l,patchFlag:c}=t,d=i.emitsOptions;if(t.dirs||t.transition)return!0;if(n&&c>=0){if(c&1024)return!0;if(c&16)return s?bs(s,o,d):!!o;if(c&8){const f=t.dynamicProps;for(let h=0;h<f.length;h++){const S=f[h];if(_r(o,s,S)&&!tn(d,S))return!0}}}else return(r||l)&&(!l||!l.$stable)?!0:s===o?!1:s?o?bs(s,o,d):!0:!!o;return!1}function bs(e,t,n){const s=Object.keys(t);if(s.length!==Object.keys(e).length)return!0;for(let r=0;r<s.length;r++){const i=s[r];if(!H(e,i)||_r(t,e,i)&&!tn(n,i))return!0}return!1}function _r(e,t,n){const s=e[n],r=t[n];return n==="style"&&V(s)&&V(r)?!Yt(s,r):s!==r}function go({vnode:e,parent:t,suspense:n},s){for(;t;){const r=t.subTree;if(r.suspense&&r.suspense.activeBranch===e&&(r.suspense.vnode.el=r.el=s,e=r),r===e)(e=t.vnode).el=s,t=t.parent;else break}n&&n.activeBranch===e&&(n.vnode.el=s)}const wr={},Sr=()=>Object.create(wr),Mr=e=>Object.getPrototypeOf(e)===wr;function vo(e,t,n,s=!1){const r={},i=Sr();e.propsDefaults=Object.create(null),Pr(e,t,r,i);for(const o in e.propsOptions[0])o in r||(r[o]=void 0);n?e.props=s?r:Si(r):e.type.props?e.props=r:e.props=i,e.attrs=i}function mo(e,t,n,s){const{props:r,attrs:i,vnode:{patchFlag:o}}=e,l=L(r),[c]=e.propsOptions;let d=!1;if((s||o>0)&&!(o&16)){if(o&8){const f=e.vnode.dynamicProps;for(let h=0;h<f.length;h++){let S=f[h];if(tn(e.emitsOptions,S))continue;const M=t[S];if(c)if(H(i,S))M!==i[S]&&(i[S]=M,d=!0);else{const B=fe(S);r[B]=kn(c,l,B,M,e,!1)}else M!==i[S]&&(i[S]=M,d=!0)}}}else{Pr(e,t,r,i)&&(d=!0);let f;for(const h in l)(!t||!H(t,h)&&((f=et(h))===h||!H(t,f)))&&(c?n&&(n[h]!==void 0||n[f]!==void 0)&&(r[h]=kn(c,l,h,void 0,e,!0)):delete r[h]);if(i!==l)for(const h in i)(!t||!H(t,h))&&(delete i[h],d=!0)}d&&Oe(e.attrs,"set","")}function Pr(e,t,n,s){const[r,i]=e.propsOptions;let o=!1,l;if(t)for(let c in t){if(pt(c))continue;const d=t[c];let f;r&&H(r,f=fe(c))?!i||!i.includes(f)?n[f]=d:(l||(l={}))[f]=d:tn(e.emitsOptions,c)||(!(c in s)||d!==s[c])&&(s[c]=d,o=!0)}if(i){const c=L(n),d=l||q;for(let f=0;f<i.length;f++){const h=i[f];n[h]=kn(r,c,h,d[h],e,!H(d,h))}}return o}function kn(e,t,n,s,r,i){const o=e[n];if(o!=null){const l=H(o,"default");if(l&&s===void 0){const c=o.default;if(o.type!==Function&&!o.skipFactory&&O(c)){const{propsDefaults:d}=r;if(n in d)s=d[n];else{const f=Ct(r);s=d[n]=c.call(null,t),f()}}else s=c;r.ce&&r.ce._setProp(n,s)}o[0]&&(i&&!l?s=!1:o[1]&&(s===""||s===et(n))&&(s=!0))}return s}const bo=new WeakMap;function Tr(e,t,n=!1){const s=n?bo:t.propsCache,r=s.get(e);if(r)return r;const i=e.props,o={},l=[];let c=!1;if(!O(e)){const f=h=>{c=!0;const[S,M]=Tr(h,t,!0);X(o,S),M&&l.push(...M)};!n&&t.mixins.length&&t.mixins.forEach(f),e.extends&&f(e.extends),e.mixins&&e.mixins.forEach(f)}if(!i&&!c)return V(e)&&s.set(e,ze),ze;if(A(i))for(let f=0;f<i.length;f++){const h=fe(i[f]);ys(h)&&(o[h]=q)}else if(i)for(const f in i){const h=fe(f);if(ys(h)){const S=i[f],M=o[h]=A(S)||O(S)?{type:S}:X({},S),B=M.type;let E=!1,K=!0;if(A(B))for(let $=0;$<B.length;++$){const R=B[$],D=O(R)&&R.name;if(D==="Boolean"){E=!0;break}else D==="String"&&(K=!1)}else E=O(B)&&B.name==="Boolean";M[0]=E,M[1]=K,(E||H(M,"default"))&&l.push(h)}}const d=[o,l];return V(e)&&s.set(e,d),d}function ys(e){return e[0]!=="$"&&!pt(e)}const Kn=e=>e==="_"||e==="_ctx"||e==="$stable",zn=e=>A(e)?e.map(_e):[_e(e)],yo=(e,t,n)=>{if(t._n)return t;const s=Bi((...r)=>zn(t(...r)),n);return s._c=!1,s},Cr=(e,t,n)=>{const s=e._ctx;for(const r in e){if(Kn(r))continue;const i=e[r];if(O(i))t[r]=yo(r,i,s);else if(i!=null){const o=zn(i);t[r]=()=>o}}},kr=(e,t)=>{const n=zn(t);e.slots.default=()=>n},Er=(e,t,n)=>{for(const s in t)(n||!Kn(s))&&(e[s]=t[s])},xo=(e,t,n)=>{const s=e.slots=Sr();if(e.vnode.shapeFlag&32){const r=t._;r?(Er(s,t,n),n&&Fs(s,"_",r,!0)):Cr(t,s)}else t&&kr(e,t)},_o=(e,t,n)=>{const{vnode:s,slots:r}=e;let i=!0,o=q;if(s.shapeFlag&32){const l=t._;l?n&&l===1?i=!1:Er(r,t,n):(i=!t.$stable,Cr(t,r)),o=t}else t&&(kr(e,t),o={default:1});if(i)for(const l in r)!Kn(l)&&o[l]==null&&delete r[l]},ie=To;function wo(e){return So(e)}function So(e,t){const n=Gt();n.__VUE__=!0;const{insert:s,remove:r,patchProp:i,createElement:o,createText:l,createComment:c,setText:d,setElementText:f,parentNode:h,nextSibling:S,setScopeId:M=Se,insertStaticContent:B}=e,E=(a,u,p,b=null,v=null,m=null,_=void 0,x=null,y=!!u.dynamicChildren)=>{if(a===u)return;a&&!ut(a,u)&&(b=It(a),ae(a,v,m,!0),a=null),u.patchFlag===-2&&(y=!1,u.dynamicChildren=null),u.dynamicChildren&&a&&a.dynamicChildren&&a.dynamicChildren.hasOnce&&(u.dynamicChildren===ze&&(u.dynamicChildren=[]),u.dynamicChildren.hasOnce=!0);const{type:g,ref:P,shapeFlag:w}=u;switch(g){case nn:K(a,u,p,b);break;case Ie:$(a,u,p,b);break;case gn:a==null&&R(u,p,b,_);break;case ue:Et(a,u,p,b,v,m,_,x,y);break;default:w&1?J(a,u,p,b,v,m,_,x,y):w&6?At(a,u,p,b,v,m,_,x,y):(w&64||w&128)&&g.process(a,u,p,b,v,m,_,x,y,lt)}P!=null&&v?vt(P,a&&a.ref,m,u||a,!u):P==null&&a&&a.ref!=null&&vt(a.ref,null,m,a,!0)},K=(a,u,p,b)=>{if(a==null)s(u.el=l(u.children),p,b);else{const v=u.el=a.el;u.children!==a.children&&d(v,u.children)}},$=(a,u,p,b)=>{a==null?s(u.el=c(u.children||""),p,b):u.el=a.el},R=(a,u,p,b)=>{[a.el,a.anchor]=B(a.children,u,p,b,a.el,a.anchor)},D=({el:a,anchor:u},p,b)=>{let v;for(;a&&a!==u;)v=S(a),s(a,p,b),a=v;s(u,p,b)},C=({el:a,anchor:u})=>{let p;for(;a&&a!==u;)p=S(a),r(a),a=p;r(u)},J=(a,u,p,b,v,m,_,x,y)=>{if(u.type==="svg"?_="svg":u.type==="math"&&(_="mathml"),a==null)He(u,p,b,v,m,_,x,y);else{const g=a.el&&a.el._isVueCE?a.el:null;try{g&&g._beginPatch(),kt(a,u,v,m,_,x,y)}finally{g&&g._endPatch()}}},He=(a,u,p,b,v,m,_,x)=>{let y,g;const{props:P,shapeFlag:w,transition:T,dirs:k}=a;if(y=a.el=o(a.type,m,P&&P.is,P),w&8?f(y,a.children):w&16&&Be(a.children,y,null,b,v,hn(a,m),_,x),k&&$e(a,null,b,"created"),he(y,a,a.scopeId,_,b),P){for(const N in P)N!=="value"&&!pt(N)&&i(y,N,null,P[N],m,b);"value"in P&&i(y,"value",null,P.value,m),(g=P.onVnodeBeforeMount)&&be(g,b,a)}k&&$e(a,null,b,"beforeMount");const I=Mo(v,T);I&&T.beforeEnter(y),s(y,u,p),((g=P&&P.onVnodeMounted)||I||k)&&ie(()=>{try{g&&be(g,b,a),I&&T.enter(y),k&&$e(a,null,b,"mounted")}finally{}},v)},he=(a,u,p,b,v)=>{if(p&&M(a,p),b)for(let m=0;m<b.length;m++)M(a,b[m]);if(v){let m=v.subTree;if(u===m||Ir(m.type)&&(m.ssContent===u||m.ssFallback===u)){const _=v.vnode;he(a,_,_.scopeId,_.slotScopeIds,v.parent)}}},Be=(a,u,p,b,v,m,_,x,y=0)=>{for(let g=y;g<a.length;g++){const P=a[g]=x?Ee(a[g]):_e(a[g]);E(null,P,u,p,b,v,m,_,x)}},kt=(a,u,p,b,v,m,_)=>{const x=u.el=a.el;let{patchFlag:y,dynamicChildren:g,dirs:P}=u;y|=a.patchFlag&16;const w=a.props||q,T=u.props||q;let k;if(p&&We(p,!1),(k=T.onVnodeBeforeUpdate)&&be(k,p,u,a),P&&$e(u,a,p,"beforeUpdate"),p&&We(p,!0),g&&(!a.dynamicChildren||a.dynamicChildren.length!==g.length)&&(y=0,_=!1,g=null),(w.innerHTML&&T.innerHTML==null||w.textContent&&T.textContent==null)&&f(x,""),g?Ue(a.dynamicChildren,g,x,p,b,hn(u,v),m):_||j(a,u,x,null,p,b,hn(u,v),m,!1),y>0){if(y&16)it(x,w,T,p,v);else if(y&2&&w.class!==T.class&&i(x,"class",null,T.class,v),y&4&&i(x,"style",w.style,T.style,v),y&8){const I=u.dynamicProps;for(let N=0;N<I.length;N++){const F=I[N],z=w[F],G=T[F];(G!==z||F==="value")&&i(x,F,z,G,v,p)}}y&1&&a.children!==u.children&&f(x,u.children)}else!_&&g==null&&it(x,w,T,p,v);((k=T.onVnodeUpdated)||P)&&ie(()=>{k&&be(k,p,u,a),P&&$e(u,a,p,"updated")},b)},Ue=(a,u,p,b,v,m,_)=>{for(let x=0;x<u.length;x++){const y=a[x],g=u[x],P=y.el||En(y),w=P&&(y.type===ue||!ut(y,g)||y.shapeFlag&198)?h(P):p;E(y,g,w,null,b,v,m,_,!0)}},it=(a,u,p,b,v)=>{if(u!==p){if(u!==q)for(const m in u)!pt(m)&&!(m in p)&&i(a,m,u[m],null,v,b);for(const m in p){if(pt(m))continue;const _=p[m],x=u[m];_!==x&&m!=="value"&&i(a,m,x,_,v,b)}"value"in p&&i(a,"value",u.value,p.value,v)}},Et=(a,u,p,b,v,m,_,x,y)=>{const g=u.el=a?a.el:l(""),P=u.anchor=a?a.anchor:l("");let{patchFlag:w,dynamicChildren:T,slotScopeIds:k}=u;k&&(x=x?x.concat(k):k),a==null?(s(g,p,b),s(P,p,b),Be(u.children||[],p,P,v,m,_,x,y)):w>0&&w&64&&T&&a.dynamicChildren&&a.dynamicChildren.length===T.length?(Ue(a.dynamicChildren,T,p,v,m,_,x),(u.key!=null||v&&u===v.subTree)&&Ar(a,u,!0)):j(a,u,p,P,v,m,_,x,y)},At=(a,u,p,b,v,m,_,x,y)=>{u.slotScopeIds=x,a==null?u.shapeFlag&512?v.ctx.activate(u,p,b,_,y):sn(u,p,b,v,m,_,y):Gn(a,u,y)},sn=(a,u,p,b,v,m,_)=>{const x=a.component=Do(a,b,v);if(Wn(a)&&(x.ctx.renderer=lt),Lo(x,!1,_),x.asyncDep){if(v&&v.registerDep(x,ee,_,m),!a.el){const y=x.subTree=Qe(Ie);$(null,y,u,p),a.placeholder=y.el}}else ee(x,a,u,p,v,m,_)},Gn=(a,u,p)=>{const b=u.component=a.component;if(ho(a,u,p))if(b.asyncDep&&!b.asyncResolved){u.el=a.el,u.placeholder=a.placeholder,W(b,u,p);return}else b.next=u,b.update();else u.el=a.el,u.placeholder=a.placeholder,b.vnode=u},ee=(a,u,p,b,v,m,_)=>{const x=()=>{if(a.isMounted){let{next:w,bu:T,u:k,parent:I,vnode:N}=a;{const ve=Or(a);if(ve){w&&(w.el=N.el,W(a,w,_)),ve.asyncDep.then(()=>{ie(()=>{a.isUnmounted||g()},v)});return}}let F=w,z;We(a,!1),w?(w.el=N.el,W(a,w,_)):w=N,T&&on(T),(z=w.props&&w.props.onVnodeBeforeUpdate)&&be(z,I,w,N),We(a,!0);const G=ms(a),ge=a.subTree;a.subTree=G,E(ge,G,h(ge.el),It(ge),a,v,m),w.el=G.el,F===null&&go(a,G.el),k&&ie(k,v),(z=w.props&&w.props.onVnodeUpdated)&&ie(()=>be(z,I,w,N),v)}else{let w;const{el:T,props:k}=u,{bm:I,m:N,parent:F,root:z,type:G}=a,ge=mt(u);We(a,!1),I&&on(I),!ge&&(w=k&&k.onVnodeBeforeMount)&&be(w,F,u),We(a,!0);{z.ce&&z.ce._hasShadowRoot()&&z.ce._injectChildStyle(G,a.parent?a.parent.type:void 0);const ve=a.subTree=ms(a);E(null,ve,p,b,a,v,m),u.el=ve.el}if(N&&ie(N,v),!ge&&(w=k&&k.onVnodeMounted)){const ve=u;ie(()=>be(w,F,ve),v)}(u.shapeFlag&256||F&&mt(F.vnode)&&F.vnode.shapeFlag&256)&&a.a&&ie(a.a,v),a.isMounted=!0,u=p=b=null}};a.scope.on();const y=a.effect=new Ns(x);a.scope.off();const g=a.update=y.run.bind(y),P=a.job=y.runIfDirty.bind(y);P.i=a,P.id=a.uid,y.scheduler=()=>$n(P),We(a,!0),g()},W=(a,u,p)=>{u.component=a;const b=a.vnode.props;a.vnode=u,a.next=null,mo(a,u.props,b,p),_o(a,u.children,p),Pe(),ir(a),Te()},j=(a,u,p,b,v,m,_,x,y=!1)=>{const g=a&&a.children,P=a?a.shapeFlag:0,w=u.children,{patchFlag:T,shapeFlag:k}=u;if(T>0){if(T&128){Ot(g,w,p,b,v,m,_,x,y);return}else if(T&256){qe(g,w,p,b,v,m,_,x,y);return}}k&8?(P&16&&ot(g,v,m),w!==g&&f(p,w)):P&16?k&16?Ot(g,w,p,b,v,m,_,x,y):ot(g,v,m,!0):(P&8&&f(p,""),k&16&&Be(w,p,b,v,m,_,x,y))},qe=(a,u,p,b,v,m,_,x,y)=>{a=a||ze,u=u||ze;const g=a.length,P=u.length,w=Math.min(g,P);let T;for(T=0;T<w;T++){const k=u[T]=y?Ee(u[T]):_e(u[T]);E(a[T],k,p,null,v,m,_,x,y)}g>P?ot(a,v,m,!0,!1,w):Be(u,p,b,v,m,_,x,y,w)},Ot=(a,u,p,b,v,m,_,x,y)=>{let g=0;const P=u.length;let w=a.length-1,T=P-1;for(;g<=w&&g<=T;){const k=a[g],I=u[g]=y?Ee(u[g]):_e(u[g]);if(ut(k,I))E(k,I,p,null,v,m,_,x,y);else break;g++}for(;g<=w&&g<=T;){const k=a[w],I=u[T]=y?Ee(u[T]):_e(u[T]);if(ut(k,I))E(k,I,p,null,v,m,_,x,y);else break;w--,T--}if(g>w){if(g<=T){const k=T+1,I=k<P?u[k].el:b;for(;g<=T;)E(null,u[g]=y?Ee(u[g]):_e(u[g]),p,I,v,m,_,x,y),g++}}else if(g>T)for(;g<=w;)ae(a[g],v,m,!0),g++;else{const k=g,I=g,N=new Map;for(g=I;g<=T;g++){const oe=u[g]=y?Ee(u[g]):_e(u[g]);oe.key!=null&&N.set(oe.key,g)}let F,z=0;const G=T-I+1;let ge=!1,ve=0;const at=new Array(G);for(g=0;g<G;g++)at[g]=0;for(g=k;g<=w;g++){const oe=a[g];if(z>=G){ae(oe,v,m,!0);continue}let me;if(oe.key!=null)me=N.get(oe.key);else for(F=I;F<=T;F++)if(at[F-I]===0&&ut(oe,u[F])){me=F;break}me===void 0?ae(oe,v,m,!0):(at[me-I]=g+1,me>=ve?ve=me:ge=!0,E(oe,u[me],p,null,v,m,_,x,y),z++)}const es=ge?Po(at):ze;for(F=es.length-1,g=G-1;g>=0;g--){const oe=I+g,me=u[oe],ts=u[oe+1],ns=oe+1<P?ts.el||En(ts):b;at[g]===0?E(null,me,p,ns,v,m,_,x,y):ge&&(F<0||g!==es[F]?Ve(me,p,ns,2):F--)}}},Ve=(a,u,p,b,v=null)=>{const{el:m,type:_,transition:x,children:y,shapeFlag:g}=a;if(g&6){Ve(a.component.subTree,u,p,b);return}if(g&128){a.suspense.move(u,p,b);return}if(g&64){_.move(a,u,p,lt);return}if(_===ue){s(m,u,p);for(let w=0;w<y.length;w++)Ve(y[w],u,p,b);s(a.anchor,u,p);return}if(_===gn){D(a,u,p);return}if(b!==2&&g&1&&x)if(b===0)x.persisted&&!m[dn]?s(m,u,p):(x.beforeEnter(m),s(m,u,p),ie(()=>x.enter(m),v));else{const{leave:w,delayLeave:T,afterLeave:k}=x,I=()=>{a.ctx.isUnmounted?r(m):s(m,u,p)},N=()=>{const F=m._isLeaving||!!m[dn];m._isLeaving&&m[dn](!0),x.persisted&&!F?I():w(m,()=>{I(),k&&k()})};T?T(m,I,N):N()}else s(m,u,p)},ae=(a,u,p,b=!1,v=!1)=>{const{type:m,props:_,ref:x,children:y,dynamicChildren:g,shapeFlag:P,patchFlag:w,dirs:T,cacheIndex:k,memo:I}=a;if((w===-2||g&&g.hasOnce)&&(v=!1),x!=null&&(Pe(),vt(x,null,p,a,!0),Te()),k!=null&&(!a.ctx||a.ctx===u)&&(u.renderCache[k]=void 0),P&256){u.ctx.deactivate(a);return}const N=P&1&&T,F=!mt(a);let z;if(F&&(z=_&&_.onVnodeBeforeUnmount)&&be(z,u,a),P&6)jr(a.component,p,b);else{if(P&128){a.suspense.unmount(p,b);return}N&&$e(a,null,u,"beforeUnmount"),P&64?a.type.remove(a,u,p,lt,b):g&&!g.hasOnce&&(m!==ue||w>0&&w&64)?ot(g,u,p,!1,!0):(m===ue&&w&384||!v&&P&16)&&ot(y,u,p),b&&Yn(a)}const G=I!=null&&k==null;(F&&(z=_&&_.onVnodeUnmounted)||N||G)&&ie(()=>{z&&be(z,u,a),N&&$e(a,null,u,"unmounted"),G&&(a.el=null)},p)},Yn=a=>{const{type:u,el:p,anchor:b,transition:v}=a,m=u===ue;if(m&&!v){Qn(p,b);return}if(u===gn){C(a),v&&!v.persisted&&v.afterLeave&&v.afterLeave();return}const _=m?Mn(a):a,x=()=>{m?h(p)&&Qn(p,b):r(p),v&&!v.persisted&&v.afterLeave&&v.afterLeave()};if(_&&_.shapeFlag&1&&v&&!v.persisted){const{leave:y,delayLeave:g}=v,P=_.el,w=()=>y(P,x);g?g(P,x,w):w()}else x()},Qn=(a,u)=>{let p;for(;a!==u;)p=S(a),r(a),a=p;r(u)},jr=(a,u,p)=>{const{bum:b,scope:v,job:m,subTree:_,um:x,m:y,a:g}=a;xs(y),xs(g),b&&on(b),v.stop(),m?(m.flags|=8,ae(_,a,u,p)):a.vnode.el&&_&&(_.transition=a.vnode.transition,ae(_,a,u,p)),x&&ie(x,u),ie(()=>{a.isUnmounted=!0},u)},ot=(a,u,p,b=!1,v=!1,m=0)=>{for(let _=m;_<a.length;_++)ae(a[_],u,p,b,v)},It=a=>{if(a.shapeFlag&6)return It(a.component.subTree);if(a.shapeFlag&128)return a.suspense.next();const u=S(a.anchor||a.el),p=u&&u[ji];return p?S(p):u},Xn=(a,u,p)=>{const b=a&&u._vnode?void 0:a&&a.component?a.component.uid:Bo();Hi(()=>{a==null?u._vnode&&ae(u._vnode,null,null,!0):E(u._vnode||null,a,u,null,null,null,p),u._vnode=a},b)},lt={p:E,um:ae,m:Ve,r:Yn,mt:sn,mc:Be,pc:j,pbc:Ue,n:It,o:e};return{render:Xn,hydrate:void 0,createApp:lo(Xn)}}function hn({type:e,props:t},n){return n==="svg"&&e==="foreignObject"||n==="mathml"&&e==="annotation-xml"&&t&&t.encoding&&t.encoding.includes("html")?void 0:n}function We({effect:e,job:t},n){n?(e.flags|=32,t.flags|=4):(e.flags&=-33,t.flags&=-5)}function Mo(e,t){return(!e||e&&!e.pendingBranch)&&t&&!t.persisted}function Ar(e,t,n=!1){const s=e.children,r=t.children;if(A(s)&&A(r))for(let i=0;i<s.length;i++){const o=s[i];let l=r[i];l.shapeFlag&1&&!l.dynamicChildren&&((l.patchFlag<=0||l.patchFlag===32)&&(l=r[i]=Ee(r[i]),l.el=o.el),!n&&l.patchFlag!==-2&&Ar(o,l)),l.type===nn&&(l.patchFlag===-1&&(l=r[i]=Ee(l)),l.el=o.el),l.type===Ie&&!l.el&&(l.el=o.el)}}function Po(e){const t=e.slice(),n=[0];let s,r,i,o,l;const c=e.length;for(s=0;s<c;s++){const d=e[s];if(d!==0){if(r=n[n.length-1],e[r]<d){t[s]=r,n.push(s);continue}for(i=0,o=n.length-1;i<o;)l=i+o>>1,e[n[l]]<d?i=l+1:o=l;d<e[n[i]]&&(i>0&&(t[s]=n[i-1]),n[i]=s)}}for(i=n.length,o=n[i-1];i-- >0;)n[i]=o,o=t[o];return n}function Or(e){const t=e.subTree.component;if(t)return t.asyncDep&&!t.asyncResolved?t:Or(t)}function xs(e){if(e)for(let t=0;t<e.length;t++)e[t].flags|=8}function En(e){if(e.placeholder)return e.placeholder;const t=e.component;return t?En(t.subTree):null}const Ir=e=>e.__isSuspense;function To(e,t){t&&t.pendingBranch?A(e)?t.effects.push(...e):t.effects.push(e):Ri(e)}const ue=Symbol.for("v-fgt"),nn=Symbol.for("v-txt"),Ie=Symbol.for("v-cmt"),gn=Symbol.for("v-stc"),Ye=[];let le=null;function Co(e=!1){Ye.push(le=e?null:[])}function Rr(){Ye.pop(),le=Ye[Ye.length-1]||null}let wt=1;function _s(e,t=!1){wt+=e,e<0&&le&&t&&(le.hasOnce=!0)}function ko(e){return e.dynamicChildren=wt>0?le||ze:null,Rr(),wt>0&&le&&le.push(e),e}function Eo(e,t,n,s,r,i){return ko(Br(e,t,n,s,r,i,!0))}function Zn(e){return e?e.__v_isVNode===!0:!1}function ut(e,t){return e.type===t.type&&e.key===t.key}const Hr=({key:e})=>e??null,Lt=({ref:e,ref_key:t,ref_for:n})=>(typeof e=="number"&&(e=""+e),e!=null?Z(e)||re(e)||O(e)?{i:we,r:e,k:t,f:!!n}:e:null);function Br(e,t=null,n=null,s=0,r=null,i=e===ue?0:1,o=!1,l=!1){const c={__v_isVNode:!0,__v_skip:!0,type:e,props:t,key:t&&Hr(t),ref:t&&Lt(t),scopeId:ar,slotScopeIds:null,children:n,component:null,suspense:null,ssContent:null,ssFallback:null,dirs:null,transition:null,el:null,anchor:null,target:null,targetStart:null,targetAnchor:null,staticCount:0,shapeFlag:i,patchFlag:s,dynamicProps:r,dynamicChildren:null,appContext:null,ctx:we};return l?(Wt(c,n),i&128&&e.normalize(c)):n&&(c.shapeFlag|=Z(n)?8:16),wt>0&&!o&&le&&(c.patchFlag>0||i&6)&&c.patchFlag!==32&&le.push(c),c}const Qe=Ao;function Ao(e,t=null,n=null,s=0,r=null,i=!1){if((!e||e===Xi)&&(e=Ie),Zn(e)){const l=rt(e,t,!0);return n&&Wt(l,n),wt>0&&!i&&le&&(l.shapeFlag&6?le[le.indexOf(e)]=l:le.push(l)),l.patchFlag=-2,l}if(qo(e)&&(e=e.__vccOpts),t){t=Oo(t);let{class:l,style:c}=t;l&&!Z(l)&&(t.class=Bn(l)),V(c)&&(Vn(c)&&!A(c)&&(c=X({},c)),t.style=Hn(c))}const o=Z(e)?1:Ir(e)?128:Xt(e)?64:V(e)?4:O(e)?2:0;return Br(e,t,n,s,r,o,i,!0)}function Oo(e){return e?Vn(e)||Mr(e)?X({},e):e:null}function rt(e,t,n=!1,s=!1){const{props:r,ref:i,patchFlag:o,children:l,transition:c}=e,d=t?Ro(r||{},t):r,f={__v_isVNode:!0,__v_skip:!0,type:e.type,props:d,key:d&&Hr(d),ref:t&&t.ref?n&&i?A(i)?i.concat(Lt(t)):[i,Lt(t)]:Lt(t):i,scopeId:e.scopeId,slotScopeIds:e.slotScopeIds,children:l,target:e.target,targetStart:e.targetStart,targetAnchor:e.targetAnchor,staticCount:e.staticCount,shapeFlag:e.shapeFlag,patchFlag:t&&e.type!==ue?o===-1?16:o|16:o,dynamicProps:e.dynamicProps,dynamicChildren:e.dynamicChildren,appContext:e.appContext,dirs:e.dirs,transition:c,component:e.component,suspense:e.suspense,ssContent:e.ssContent&&rt(e.ssContent),ssFallback:e.ssFallback&&rt(e.ssFallback),placeholder:e.placeholder,el:e.el,anchor:e.anchor,ctx:e.ctx,ce:e.ce,cacheIndex:e.cacheIndex};return c&&s&&qt(f,c.clone(f)),f}function Io(e=" ",t=0){return Qe(nn,null,e,t)}function _e(e){return e==null||typeof e=="boolean"?Qe(Ie):A(e)?Qe(ue,null,e.slice()):Zn(e)?Ee(e):Qe(nn,null,String(e))}function Ee(e){return e.el===null&&e.patchFlag!==-1||e.memo?e:rt(e)}function Wt(e,t){let n=0;const{shapeFlag:s}=e;if(t==null)t=null;else if(A(t))n=16;else if(typeof t=="object")if(s&65){const r=t.default;r&&(r._c&&(r._d=!1),Wt(e,r()),r._c&&(r._d=!0));return}else{n=32;const r=t._;!r&&!Mr(t)?t._ctx=we:r===3&&we&&(we.slots._===1?t._=1:(t._=2,e.patchFlag|=1024))}else if(O(t)){if(s&65){Wt(e,{default:t});return}t={default:t,_ctx:we},n=32}else t=String(t),s&64?(n=16,t=[Io(t)]):n=8;e.children=t,e.shapeFlag|=n}function Ro(...e){const t={};for(let n=0;n<e.length;n++){const s=e[n];for(const r in s)if(r==="class")t.class!==s.class&&(t.class=Bn([t.class,s.class]));else if(r==="style")t.style=Hn([t.style,s.style]);else if(zt(r)){const i=t[r],o=s[r];o&&i!==o&&!(A(i)&&i.includes(o))?t[r]=i?[].concat(i,o):o:o==null&&i==null&&!Zt(r)&&(t[r]=o)}else r!==""&&(t[r]=s[r])}return t}function be(e,t,n,s=null){pe(e,t,7,[n,s])}const Ho=br();let Dr=0;function Bo(){return Dr}function Do(e,t,n){const s=e.type,r=(t?t.appContext:e.appContext)||Ho,i={uid:Dr++,vnode:e,type:s,parent:t,appContext:r,root:null,next:null,subTree:null,effect:null,update:null,job:null,scope:new ii(!0),render:null,proxy:null,exposed:null,exposeProxy:null,withProxy:null,provides:t?t.provides:Object.create(r.provides),ids:t?t.ids:["",0,0],accessCache:null,renderCache:[],components:null,directives:null,propsOptions:Tr(s,r),emitsOptions:yr(s,r),emit:null,emitted:null,propsDefaults:q,inheritAttrs:s.inheritAttrs,ctx:q,data:q,props:q,attrs:q,slots:q,refs:q,setupState:q,setupContext:null,suspense:n,suspenseId:n?n.pendingId:0,asyncDep:null,asyncResolved:!1,isMounted:!1,isUnmounted:!1,isDeactivated:!1,bc:null,c:null,bm:null,m:null,bu:null,u:null,um:null,bum:null,da:null,a:null,rtg:null,rtc:null,ec:null,sp:null};return i.ctx={_:i},i.root=t?t.root:i,i.emit=co.bind(null,i),e.ce&&e.ce(i),i}let se=null;const Fo=()=>se||we;let Kt,St;{const e=Gt(),t=(n,s)=>{let r;return(r=e[n])||(r=e[n]=[]),r.push(s),i=>{r.length>1?r.forEach(o=>o(i)):r[0](i)}};Kt=t("__VUE_INSTANCE_SETTERS__",n=>se=n),St=t("__VUE_SSR_SETTERS__",n=>Mt=n)}const Ct=e=>{const t=se;return Kt(e),e.scope.on(),()=>{e.scope.off(),Kt(t)}},ws=()=>{se&&se.scope.off(),Kt(null)};function Fr(e){return e.vnode.shapeFlag&4}let Mt=!1;function Lo(e,t=!1,n=!1){t&&St(t);const{props:s,children:r}=e.vnode,i=Fr(e);vo(e,s,i,t),xo(e,r,n||t);const o=i?No(e,t):void 0;return t&&St(!1),o}function No(e,t){const n=e.type;e.accessCache=Object.create(null),e.proxy=new Proxy(e.ctx,eo);const{setup:s}=n;if(s){Pe();const r=e.setupContext=s.length>1?Uo(e):null,i=Ct(e),o=Tt(s,e,0,[e.props,r]),l=Bs(o);if(Te(),i(),(l||e.sp)&&!mt(e)&&dr(e),l){if(o.then(ws,ws),t)return o.then(c=>{St(!0);try{Ss(e,c,t)}finally{St(!1)}}).catch(c=>{Qt(c,e,0)});e.asyncDep=o}else Ss(e,o)}else Lr(e)}function Ss(e,t,n){O(t)?e.type.__ssrInlineRender?e.ssrRender=t:e.render=t:V(t)&&(e.setupState=nr(t)),Lr(e)}function Lr(e,t,n){const s=e.type;e.render||(e.render=s.render||Se);{const r=Ct(e);Pe();try{to(e)}finally{Te(),r()}}}const jo={get(e,t){return Q(e,"get",""),e[t]}};function Uo(e){const t=n=>{e.exposed=n||{}};return{attrs:new Proxy(e.attrs,jo),slots:e.slots,emit:e.emit,expose:t}}function Jn(e){return e.exposed?e.exposeProxy||(e.exposeProxy=new Proxy(nr(Mi(e.exposed)),{get(t,n){if(n in t)return t[n];if(n in bt)return bt[n](e)},has(t,n){return n in t||n in bt}})):e.proxy}function qo(e){return O(e)&&"__vccOpts"in e}const Vo=(e,t)=>Ci(e,t,Mt),$o="3.5.44";/**
* @vue/runtime-dom v3.5.44
* (c) 2018-present Yuxi (Evan) You and Vue contributors
* @license MIT
**/let An;const Ms=typeof window<"u"&&window.trustedTypes;if(Ms)try{An=Ms.createPolicy("vue",{createHTML:e=>e})}catch{}const Nr=An?e=>An.createHTML(e):e=>e,Wo="http://www.w3.org/2000/svg",Ko="http://www.w3.org/1998/Math/MathML",ke=typeof document<"u"?document:null,Ps=ke&&ke.createElement("template"),zo={insert:(e,t,n)=>{t.insertBefore(e,n||null)},remove:e=>{const t=e.parentNode;t&&t.removeChild(e)},createElement:(e,t,n,s)=>{const r=t==="svg"?ke.createElementNS(Wo,e):t==="mathml"?ke.createElementNS(Ko,e):n?ke.createElement(e,{is:n}):ke.createElement(e);return e==="select"&&s&&s.multiple!=null&&r.setAttribute("multiple",s.multiple),r},createText:e=>ke.createTextNode(e),createComment:e=>ke.createComment(e),setText:(e,t)=>{e.nodeValue=t},setElementText:(e,t)=>{e.textContent=t},parentNode:e=>e.parentNode,nextSibling:e=>e.nextSibling,querySelector:e=>ke.querySelector(e),setScopeId(e,t){e.setAttribute(t,"")},insertStaticContent(e,t,n,s,r,i){const o=n?n.previousSibling:t.lastChild;if(r&&(r===i||r.nextSibling))for(;t.insertBefore(r.cloneNode(!0),n),!(r===i||!(r=r.nextSibling)););else{Ps.innerHTML=Nr(s==="svg"?`<svg>${e}</svg>`:s==="mathml"?`<math>${e}</math>`:e);const l=Ps.content;if(s==="svg"||s==="mathml"){const c=l.firstChild;for(;c.firstChild;)l.appendChild(c.firstChild);l.removeChild(c)}t.insertBefore(l,n)}return[o?o.nextSibling:t.firstChild,n?n.previousSibling:t.lastChild]}},Zo=Symbol("_vtc");function Jo(e,t,n){const s=e[Zo];s&&(t=(t?[t,...s]:[...s]).join(" ")),t==null?e.removeAttribute("class"):n?e.setAttribute("class",t):e.className=t}const Ts=Symbol("_vod"),Go=Symbol("_vsh"),Yo=Symbol(""),Qo=/(?:^|;)\s*display\s*:/;function Xo(e,t,n){const s=e.style,r=Z(n);let i=!1;if(n&&!r){if(t)if(Z(t))for(const o of t.split(";")){const l=o.slice(0,o.indexOf(":")).trim();n[l]==null&&dt(s,l,"")}else for(const o in t)n[o]==null&&dt(s,o,"");for(const o in n){o==="display"&&(i=!0);const l=n[o];l!=null?tl(e,o,!Z(t)&&t?t[o]:void 0,l)||dt(s,o,l):dt(s,o,"")}}else if(r){if(t!==n){const o=s[Yo];o&&(n+=";"+o),s.cssText=n,i=Qo.test(n)}}else t&&e.removeAttribute("style");Ts in e&&((!r||t!==n)&&(e[Ts]=i?s.display:""),e[Go]&&(s.display="none"))}const Dt=/\s*!important$/;function dt(e,t,n){if(A(n))n.forEach(s=>dt(e,t,s));else if(n==null&&(n=""),t.startsWith("--"))Dt.test(n)?e.setProperty(t,n.replace(Dt,""),"important"):e.setProperty(t,n);else{const s=el(e,t);Dt.test(n)?e.setProperty(et(s),n.replace(Dt,""),"important"):e[s]=n}}const Cs=["Webkit","Moz","ms"],vn={};function el(e,t){const n=vn[t];if(n)return n;let s=fe(t);if(s!=="filter"&&s in e)return vn[t]=s;s=Ds(s);for(let r=0;r<Cs.length;r++){const i=Cs[r]+s;if(i in e)return vn[t]=i}return t}function tl(e,t,n,s){return e.tagName==="TEXTAREA"&&(t==="width"||t==="height")&&Z(s)&&n===s}const ks="http://www.w3.org/1999/xlink";function Es(e,t,n,s,r,i=ni(t)){s&&t.startsWith("xlink:")?n==null?e.removeAttributeNS(ks,t.slice(6,t.length)):e.setAttributeNS(ks,t,n):n==null||i&&!Ls(n)?e.removeAttribute(t):e.setAttribute(t,i?"":Le(n)?String(n):n)}function As(e,t,n,s,r){if(t==="innerHTML"||t==="textContent"){n!=null&&(e[t]=t==="innerHTML"?Nr(n):n);return}const i=e.tagName;if(t==="value"&&i!=="PROGRESS"&&!i.includes("-")){const l=i==="OPTION"?e.getAttribute("value")||"":e.value,c=n==null?e.type==="checkbox"?"on":"":String(n);(l!==c||!("_value"in e))&&(e.value=c),n==null&&e.removeAttribute(t),e._value=n;return}let o=!1;if(n===""||n==null){const l=typeof e[t];l==="boolean"?n=Ls(n):n==null&&l==="string"?(n="",o=!0):l==="number"&&(n=0,o=!0)}try{e[t]=n}catch{}o&&e.removeAttribute(r||t)}function nl(e,t,n,s){e.addEventListener(t,n,s)}function sl(e,t,n,s){e.removeEventListener(t,n,s)}const Os=Symbol("_vei");function rl(e,t,n,s,r=null){const i=e[Os]||(e[Os]={}),o=i[t];if(s&&o)o.value=s;else{const[l,c]=ll(t);if(s){const d=i[t]=ul(s,r);nl(e,l,d,c)}else o&&(sl(e,l,o,c),i[t]=void 0)}}const il=/(Once|Passive|Capture)$/,ol=/^on:?(?:Once|Passive|Capture)$/;function ll(e){let t,n;for(;(n=e.match(il))&&!ol.test(e);)t||(t={}),e=e.slice(0,e.length-n[1].length),t[n[1].toLowerCase()]=!0;return[e[2]===":"?e.slice(3):et(e.slice(2)),t]}let mn=0;const al=Promise.resolve(),cl=()=>mn||(al.then(()=>mn=0),mn=Date.now());function ul(e,t){const n=s=>{if(!s._vts)s._vts=Date.now();else if(s._vts<=n.attached)return;const r=n.value;if(A(r)){const i=s.stopImmediatePropagation;s.stopImmediatePropagation=()=>{i.call(s),s._stopped=!0};const o=r.slice(),l=[s];for(let c=0;c<o.length&&!s._stopped;c++){const d=o[c];d&&pe(d,t,5,l)}}else pe(r,t,5,[s])};return n.value=e,n.attached=cl(),n}const Is=e=>e.charCodeAt(0)===111&&e.charCodeAt(1)===110&&e.charCodeAt(2)>96&&e.charCodeAt(2)<123,fl=(e,t,n,s,r,i)=>{const o=r==="svg";t==="class"?Jo(e,s,o):t==="style"?Xo(e,n,s):zt(t)?Zt(t)||rl(e,t,n,s,i):(t[0]==="."?(t=t.slice(1),!0):t[0]==="^"?(t=t.slice(1),!1):dl(e,t,s,o))?(As(e,t,s),!e.tagName.includes("-")&&(t==="value"||t==="checked"||t==="selected")&&Es(e,t,s,o,i,t!=="value")):e._isVueCE&&(pl(e,t)||e._def.__asyncLoader&&(/[A-Z]/.test(t)||!Z(s)))?As(e,fe(t),s,i,t):(t==="true-value"?e._trueValue=s:t==="false-value"&&(e._falseValue=s),Es(e,t,s,o))};function dl(e,t,n,s){if(s)return!!(t==="innerHTML"||t==="textContent"||t in e&&Is(t)&&O(n));if(t==="spellcheck"||t==="draggable"||t==="translate"||t==="autocorrect"||t==="sandbox"&&e.tagName==="IFRAME"||t==="form"||t==="list"&&e.tagName==="INPUT"||t==="type"&&e.tagName==="TEXTAREA")return!1;if(t==="width"||t==="height"){const r=e.tagName;if(r==="IMG"||r==="VIDEO"||r==="CANVAS"||r==="SOURCE")return!1}return Is(t)&&Z(n)?!1:t in e}function pl(e,t){const n=e._def.props;if(!n)return!1;const s=fe(t);return Array.isArray(n)?n.some(r=>fe(r)===s):Object.keys(n).some(r=>fe(r)===s)}const hl=X({patchProp:fl},zo);let Rs;function gl(){return Rs||(Rs=wo(hl))}const vl=((...e)=>{const t=gl().createApp(...e),{mount:n}=t;return t.mount=s=>{const r=bl(s);if(!r)return;const i=t._component;!O(i)&&!i.render&&!i.template&&(i.template=r.innerHTML),r.nodeType===1&&(r.textContent="");const o=n(r,!1,ml(r));return r instanceof Element&&(r.removeAttribute("v-cloak"),r.setAttribute("data-v-app","")),o},t});function ml(e){if(e instanceof SVGElement)return"svg";if(typeof MathMLElement=="function"&&e instanceof MathMLElement)return"mathml"}function bl(e){return Z(e)?document.querySelector(e):e}const yl=`<!DOCTYPE html>\r
<html lang="id">\r
<head>\r
<meta charset="UTF-8">\r
<meta name="viewport" content="width=device-width, initial-scale=1.0">\r
<title>Shorekeeper</title>\r
<link rel="stylesheet" href="/style.css">\r
</head>\r
<body class="bg-dark">\r
<svg class="icon-library" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">\r
  <symbol id="i-settings" viewBox="0 0 24 24"><path d="M12 8.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7Z"/><path d="m19.4 15 .1.1 1.4 1.1-1.4 2.4-1.8-.7a8 8 0 0 1-1.5.9l-.3 1.9h-2.8l-.3-1.9a8 8 0 0 1-1.5-.9l-1.8.7-1.4-2.4L7.5 15a8 8 0 0 1 0-1.8L6.1 12l1.4-2.4 1.8.7a8 8 0 0 1 1.5-.9l.3-1.9h2.8l.3 1.9a8 8 0 0 1 1.5.9l1.8-.7 1.4 2.4-1.4 1.2a8 8 0 0 1-.1 1.8Z"/></symbol>\r
  <symbol id="i-palette" viewBox="0 0 24 24"><path d="M12 3a9 9 0 1 0 0 18h1.2a2 2 0 0 0 1.5-3.3 1.8 1.8 0 0 1 1.4-3h1.2A3.7 3.7 0 0 0 21 11c0-4.4-4-8-9-8Z"/><path d="M7.5 11h.01M10 7.5h.01M14 7.5h.01M17 10h.01"/></symbol>\r
  <symbol id="i-moon" viewBox="0 0 24 24"><path d="M20.5 14.2A8.5 8.5 0 0 1 9.8 3.5 8.5 8.5 0 1 0 20.5 14.2Z"/></symbol>\r
  <symbol id="i-sun" viewBox="0 0 24 24"><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4M2 12h2m16 0h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/></symbol>\r
  <symbol id="i-book" viewBox="0 0 24 24"><path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v17H6.5A2.5 2.5 0 0 0 4 22V5.5Z"/><path d="M4 18a2 2 0 0 1 2-2h14M8 7h8m-8 4h8"/></symbol>\r
  <symbol id="i-chart" viewBox="0 0 24 24"><path d="M4 19V5m0 14h17"/><path d="m7 15 4-4 3 2 6-7"/></symbol>\r
  <symbol id="i-signal" viewBox="0 0 24 24"><path d="M3 9a14 14 0 0 1 18 0M6 12a9 9 0 0 1 12 0m-9 3a4 4 0 0 1 6 0"/><circle cx="12" cy="19" r="1"/></symbol>\r
  <symbol id="i-docker" viewBox="0 0 24 24"><path d="M3 13h3v3H3zm4 0h3v3H7zm4 0h3v3h-3zm4 0h3v3h-3zM7 9h3v3H7zm4 0h3v3h-3zm0-4h3v3h-3zm10 7c-.6 4.3-3.6 7-8.5 7H9a6 6 0 0 1-6-5"/></symbol>\r
  <symbol id="i-clock" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></symbol>\r
  <symbol id="i-note" viewBox="0 0 24 24"><path d="M14 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-9Z"/><path d="M14 3v7h7M7 14h10m-10 4h7"/></symbol>\r
  <symbol id="i-plus" viewBox="0 0 24 24"><path d="M12 5v14M5 12h14"/></symbol>\r
  <symbol id="i-search" viewBox="0 0 24 24"><circle cx="10.8" cy="10.8" r="6.8"/><path d="m16 16 5 5"/></symbol>\r
  <symbol id="i-server" viewBox="0 0 24 24"><rect x="3" y="3" width="18" height="8" rx="2"/><rect x="3" y="13" width="18" height="8" rx="2"/><path d="M7 7h.01M7 17h.01M11 7h6m-6 10h6"/></symbol>\r
  <symbol id="i-globe" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18m0-18a14 14 0 0 0 0 18"/></symbol>\r
  <symbol id="i-user" viewBox="0 0 24 24"><circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0 1 16 0"/></symbol>\r
  <symbol id="i-volume" viewBox="0 0 24 24"><path d="M11 5 6 9H3v6h3l5 4V5Zm4 4a5 5 0 0 1 0 6m3-9a9 9 0 0 1 0 12"/></symbol>\r
  <symbol id="i-volume-off" viewBox="0 0 24 24"><path d="M11 5 6 9H3v6h3l5 4V5Zm5 4 5 6m0-6-5 6"/></symbol>\r
  <symbol id="i-logout" viewBox="0 0 24 24"><path d="M10 17l5-5-5-5m5 5H3"/><path d="M12 3h6a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-6"/></symbol>\r
  <symbol id="i-shield" viewBox="0 0 24 24"><path d="M12 22s8-4 8-11V5l-8-3-8 3v6c0 7 8 11 8 11Z"/><path d="m9 12 2 2 4-4"/></symbol>\r
  <symbol id="i-trend" viewBox="0 0 24 24"><path d="M3 17 9 11l4 4 8-9"/><path d="M15 6h6v6"/></symbol>\r
  <symbol id="i-wrench" viewBox="0 0 24 24"><path d="M14.7 6.3a5 5 0 0 0-6.4 6.4L3 18l3 3 5.3-5.3a5 5 0 0 0 6.4-6.4L14 13l-3-3 3.7-3.7Z"/></symbol>\r
  <symbol id="i-mic" viewBox="0 0 24 24"><rect x="9" y="2" width="6" height="12" rx="3"/><path d="M5 10a7 7 0 0 0 14 0m-7 7v5m-4 0h8"/></symbol>\r
  <symbol id="i-close" viewBox="0 0 24 24"><path d="m6 6 12 12M18 6 6 18"/></symbol>\r
  <symbol id="i-refresh" viewBox="0 0 24 24"><path d="M20 7v5h-5M4 17v-5h5"/><path d="M5.5 9A7 7 0 0 1 18 6l2 6M4 12l2 6a7 7 0 0 0 12.5-3"/></symbol>\r
  <symbol id="i-edit" viewBox="0 0 24 24"><path d="m15 5 4 4M4 20l4-.8L19 8a2.8 2.8 0 0 0-4-4L4 15l-0 5Z"/></symbol>\r
  <symbol id="i-trash" viewBox="0 0 24 24"><path d="M3 6h18m-2 0-.9 14H5.9L5 6m4 0V4h6v2m-5 4v6m4-6v6"/></symbol>\r
  <symbol id="i-save" viewBox="0 0 24 24"><path d="M5 3h12l4 4v14H3V3h2Z"/><path d="M7 3v6h10V3M7 21v-8h10v8"/></symbol>\r
  <symbol id="i-stop" viewBox="0 0 24 24"><rect x="5" y="5" width="14" height="14" rx="2"/></symbol>\r
  <symbol id="i-play" viewBox="0 0 24 24"><path d="m7 4 14 8-14 8V4Z"/></symbol>\r
  <symbol id="i-logs" viewBox="0 0 24 24"><path d="M4 5h16M4 10h16M4 15h10M4 20h10"/></symbol>\r
  <symbol id="i-back" viewBox="0 0 24 24"><path d="m15 18-6-6 6-6M9 12h12"/></symbol>\r
  <symbol id="i-chevron-down" viewBox="0 0 24 24"><path d="m6 9 6 6 6-6"/></symbol>\r
  <symbol id="i-check" viewBox="0 0 24 24"><path d="m5 12 4 4L19 6"/></symbol>\r
  <symbol id="i-pin" viewBox="0 0 24 24"><path d="m16 3 5 5-4 1-4 4-1 5-2-2-5 5m7-14 4 4"/></symbol>\r
  <symbol id="i-star" viewBox="0 0 24 24"><path d="m12 3 2.8 5.7 6.2.9-4.5 4.4 1.1 6.2-5.6-3-5.6 3 1.1-6.2L3 9.6l6.2-.9L12 3Z"/></symbol>\r
  <symbol id="i-face" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M8 14s1.5 2 4 2 4-2 4-2M9 9h.01M15 9h.01"/></symbol>\r
  <symbol id="i-face-surprise" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><circle cx="9" cy="9" r=".7"/><circle cx="15" cy="9" r=".7"/><ellipse cx="12" cy="15" rx="2" ry="2.5"/></symbol>\r
  <symbol id="i-face-think" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M8 9h2m4 0h2m-7 7c1-2 3-3 5-3m-1 5c1-2 2-3 4-3"/></symbol>\r
  <symbol id="i-face-heart" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M7.5 9.5c1-1 2.5-.5 2.5.7 0-1.2 1.5-1.7 2.5-.7L10 12l-2.5-2.5Zm5 0c1-1 2.5-.5 2.5.7 0-1.2 1.5-1.7 2.5-.7L15 12l-2.5-2.5ZM9 16s1.2 1 3 1 3-1 3-1"/></symbol>\r
  <symbol id="i-face-angry" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="m7 9 4 1m6-1-4 1m-4 7s1.2-2 3-2 3 2 3 2"/></symbol>\r
  <symbol id="i-face-sad" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M8 10h.01M16 10h.01M8 17s1.5-3 4-3 4 3 4 3"/></symbol>\r
  <symbol id="i-face-cat" viewBox="0 0 24 24"><path d="m5 9 1-5 5 3h2l5-3 1 5a8 8 0 1 1-14 0Z"/><path d="M9 13h.01M15 13h.01m-5 3h4m-7-1-3-1m13 1 3-1"/></symbol>\r
</svg>\r
\r
<!-- LOGIN -->\r
<div id="login-screen">\r
  <h1>Shorekeeper</h1>\r
  <p>SECURE ACCESS REQUIRED</p>\r
  <input type="text"     id="un-input" placeholder="Username" autocomplete="username">\r
  <input type="password" id="pw-input" placeholder="Password" autocomplete="current-password">\r
  <button id="login-btn">MASUK</button>\r
  <span id="login-err"></span>\r
</div>\r
\r
<!-- APP -->\r
<div id="app">\r
  <canvas id="cv"></canvas>\r
  <div id="model-status" role="status" aria-live="polite">Memuat model 3D...</div>\r
  <div class="vignette"></div>\r
\r
  <!-- Toolbar -->\r
  <div id="left-toolbar">\r
    <button class="tool-btn" onclick="togglePanel('model-panel')" title="Model" aria-label="Pengaturan model"><svg class="ui-icon"><use href="#i-settings"></use></svg></button>\r
    <button class="tool-btn" onclick="togglePanel('bg-panel')" title="Background" aria-label="Pengaturan latar"><svg class="ui-icon"><use href="#i-palette"></use></svg></button>\r
    <button class="tool-btn" id="theme-btn" onclick="toggleTheme()" title="Dark/Light" aria-label="Ganti tema"><svg class="ui-icon"><use href="#i-moon"></use></svg></button>\r
  </div>\r
\r
  <!-- Panel Model -->\r
  <div id="model-panel" class="float-panel">\r
    <h3>Pengaturan Model</h3>\r
    <div class="setting-row">\r
      <label>Skala</label>\r
      <input type="range" id="s-scale" min="30" max="200" value="90"\r
        oninput="updateModel('scale',this.value);document.getElementById('v-scale').textContent=this.value+'%'">\r
      <span id="v-scale">90%</span>\r
    </div>\r
    <div class="setting-row">\r
      <label>Posisi X</label>\r
      <input type="range" id="s-x" min="-500" max="500" value="0"\r
        oninput="updateModel('x',this.value);document.getElementById('v-x').textContent=this.value">\r
      <span id="v-x">0</span>\r
    </div>\r
    <div class="setting-row">\r
      <label>Posisi Y</label>\r
      <input type="range" id="s-y" min="-300" max="300" value="0"\r
        oninput="updateModel('y',this.value);document.getElementById('v-y').textContent=this.value">\r
      <span id="v-y">0</span>\r
    </div>\r
    <hr class="panel-divider">\r
    <button class="reset-btn" onclick="resetModel()"><svg class="ui-icon"><use href="#i-refresh"></use></svg> Reset</button>\r
  </div>\r
\r
  <!-- Panel Background -->\r
  <div id="bg-panel" class="float-panel" style="top:60px">\r
    <h3>Background</h3>\r
    <div class="bg-grid">\r
      <div class="bg-preset active" data-bg="dark" onclick="setBg('dark',this)"><span>Dark</span></div>\r
      <div class="bg-preset" data-bg="ocean" onclick="setBg('ocean',this)"><span>Ocean</span></div>\r
      <div class="bg-preset" data-bg="night" onclick="setBg('night',this)"><span>Night</span></div>\r
      <div class="bg-preset" data-bg="forest" onclick="setBg('forest',this)"><span>Forest</span></div>\r
    </div>\r
    <label class="daylight-setting">\r
      <input type="checkbox" id="daylight-toggle" onchange="toggleDaylight(this.checked)">\r
      <span>\r
        <strong>Pencahayaan 3D otomatis</strong>\r
        <small id="daylight-status">Lampu model mengikuti waktu lokal</small>\r
      </span>\r
    </label>\r
    <hr class="panel-divider">\r
    <div id="bg-color-row">\r
      <label>Custom</label>\r
      <input type="color" id="bg-color" value="#06090f" oninput="setBgColor(this.value)">\r
    </div>\r
    <hr class="panel-divider">\r
    <input type="text" id="bg-url" placeholder="URL gambar..." style="width:100%;background:var(--bg-input);border:1px solid var(--border);color:var(--text-pri);padding:6px 10px;border-radius:7px;font-size:12px;outline:none;margin-bottom:6px">\r
    <button class="apply-btn" onclick="setBgImage()">Terapkan Gambar</button>\r
  </div>\r
\r
    <!-- Uptime History Panel -->\r
  <div id="uptime-panel" class="workspace-panel">\r
    <div id="uptime-header">\r
      <svg class="ui-icon"><use href="#i-chart"></use></svg>\r
      <h3>Uptime History</h3>\r
      <div class="uptime-days">\r
        <button class="uptime-day-btn active" data-days="7" onclick="setUptimeDays(7,this)">7 hari</button>\r
        <button class="uptime-day-btn" data-days="30" onclick="setUptimeDays(30,this)">30 hari</button>\r
      </div>\r
      <button id="uptime-close" onclick="toggleUptimePanel()" aria-label="Tutup uptime"><svg class="ui-icon"><use href="#i-close"></use></svg></button>\r
    </div>\r
    <div id="uptime-body">\r
      <div style="color:var(--text-muted);font-size:12px;padding:16px;text-align:center">SK sedang memuat data uptime...</div>\r
    </div>\r
  </div>\r
\r
  <!-- Proxmox cluster management -->\r
  <div id="proxmox-panel" class="workspace-panel">\r
    <div id="proxmox-header">\r
      <svg class="ui-icon"><use href="#i-server"></use></svg>\r
      <h3>Proxmox Clusters</h3>\r
      <button onclick="loadProxmoxPanel()" aria-label="Muat ulang Proxmox"><svg class="ui-icon"><use href="#i-refresh"></use></svg></button>\r
      <button onclick="openPveModal()">Tambah cluster</button>\r
      <button onclick="toggleProxmoxPanel()" aria-label="Tutup Proxmox"><svg class="ui-icon"><use href="#i-close"></use></svg></button>\r
    </div>\r
    <div id="proxmox-body">\r
      <section>\r
        <h4>Cluster</h4>\r
        <div id="proxmox-clusters">Muat data cluster untuk mulai.</div>\r
      </section>\r
      <section>\r
        <h4>VM &amp; Container</h4>\r
        <div id="proxmox-resources">Muat data resource untuk mulai.</div>\r
      </section>\r
    </div>\r
  </div>\r
\r
  <!-- Ping & Web Monitoring Dashboard -->\r
  <div id="ping-dashboard-panel" class="workspace-panel">\r
    <div id="ping-dashboard-header">\r
      <svg class="ui-icon"><use href="#i-signal"></use></svg>\r
      <h3 id="ping-dashboard-title">Ping & Web Monitor</h3>\r
      <select id="ping-dashboard-range" aria-label="Rentang histori ping" onchange="loadPingDashboard(this.value)">\r
        <option value="1">1 jam</option>\r
        <option value="6">6 jam</option>\r
        <option value="24" selected>24 jam</option>\r
        <option value="168">7 hari</option>\r
      </select>\r
      <button id="ping-dashboard-refresh" onclick="loadPingDashboard()" title="Muat ulang" aria-label="Muat ulang"><svg class="ui-icon"><use href="#i-refresh"></use></svg></button>\r
      <button id="ping-dashboard-close" onclick="togglePingDashboard()" aria-label="Tutup monitor"><svg class="ui-icon"><use href="#i-close"></use></svg></button>\r
    </div>\r
    <div class="ping-target-actions">\r
      <button type="button" onclick="togglePingTargetForm(true,'ip')"><svg class="ui-icon"><use href="#i-plus"></use></svg> Tambah Host</button>\r
      <button type="button" onclick="togglePingTargetForm(true,'http')"><svg class="ui-icon"><use href="#i-plus"></use></svg> Tambah Web</button>\r
    </div>\r
    <form id="ping-target-form" onsubmit="submitPingTarget(event)" hidden>\r
      <strong id="ping-target-form-title">Tambah Monitor</strong>\r
      <label for="ping-target-type">Jenis target</label>\r
      <select id="ping-target-type" onchange="updatePingTargetFormType(this.value)">\r
        <option value="ip">Monitoring host</option>\r
        <option value="http">Web (URL)</option>\r
      </select>\r
      <input id="ping-target-name" type="text" maxlength="100" placeholder="Nama, contoh: Web utama" required>\r
      <input id="ping-target-address" type="text" maxlength="255" placeholder="Host atau https://domain.example" required>\r
      <button type="submit">Simpan target</button>\r
      <button type="button" onclick="togglePingTargetForm(false)">Batal</button>\r
    </form>\r
    <div id="ping-dashboard-summary"></div>\r
    <div class="ping-dashboard-note">Web diperiksa dengan HTTP HEAD. Host diperiksa melalui DNS dan TCP port 80/443, bukan ICMP.</div>\r
    <div id="ping-dashboard-body">\r
      <div class="ping-dashboard-empty">Pilih Ping & Web dari menu cepat untuk memuat monitor.</div>\r
    </div>\r
  </div>\r
\r
  <!-- Docker Panel -->\r
  <div id="docker-panel" class="workspace-panel">\r
    <div id="docker-header">\r
      <svg class="ui-icon"><use href="#i-docker"></use></svg>\r
      <h3>Docker & Uptime</h3>\r
      <button id="docker-close" onclick="toggleDockerPanel()" aria-label="Tutup Docker"><svg class="ui-icon"><use href="#i-close"></use></svg></button>\r
    </div>\r
    <div style="padding:10px 10px 0;display:flex;gap:6px">\r
      <select id="docker-server-select" onchange="loadDockerContainers(this.value)" style="flex:1">\r
        <option value="">— Pilih Server —</option>\r
      </select>\r
      <button class="icon-btn" onclick="showUptimePanel()" title="Uptime History" aria-label="Riwayat uptime"><svg class="ui-icon"><use href="#i-chart"></use></svg></button>\r
    </div>\r
    <div id="docker-body">\r
      <div style="color:var(--text-muted);font-size:13px;padding:10px">Pilih server untuk lihat container.</div>\r
    </div>\r
  </div>\r
\r
  <!-- SSH Maintenance Panel -->\r
  <div id="ssh-maintenance-panel" class="workspace-panel">\r
    <div id="ssh-maintenance-header">\r
      <svg class="ui-icon"><use href="#i-wrench"></use></svg>\r
      <h3>SSH Maintenance</h3>\r
      <button onclick="loadSSHMaintenance()" title="Muat ulang" aria-label="Muat ulang"><svg class="ui-icon"><use href="#i-refresh"></use></svg></button>\r
      <button onclick="toggleSSHMaintenance()" aria-label="Tutup maintenance"><svg class="ui-icon"><use href="#i-close"></use></svg></button>\r
    </div>\r
    <div id="ssh-maintenance-content">\r
      <p class="ssh-maintenance-warning">Preset terbatas: apt-get update dan upgrade Debian/Ubuntu. Tidak menerima command shell bebas. Host non-root memerlukan sudo tanpa prompt. Pembaruan dapat mengubah paket dan memulai ulang layanan.</p>\r
      <div id="ssh-maintenance-aliases"></div>\r
      <div class="ssh-maintenance-schedule">\r
        <label><input id="ssh-maintenance-enabled" type="checkbox"> Aktifkan jadwal otomatis</label>\r
        <label for="ssh-maintenance-interval">Jalankan setiap</label>\r
        <div class="ssh-maintenance-interval">\r
          <input id="ssh-maintenance-interval" type="number" min="1" max="365" value="7">\r
          <span>hari, pukul 03.00 waktu server</span>\r
        </div>\r
      </div>\r
      <div class="ssh-maintenance-controls">\r
        <button type="button" onclick="saveSSMaintenanceConfig()">Simpan jadwal & host</button>\r
        <button type="button" class="primary" onclick="runSSHPackageUpgrade()">Jalankan sekarang</button>\r
      </div>\r
      <div id="ssh-maintenance-message" role="status"></div>\r
      <h4>Riwayat dan hasil</h4>\r
      <div id="ssh-maintenance-runs"></div>\r
    </div>\r
  </div>\r
\r
  <!-- SK Speech Bubble -->\r
  <div id="sk-speech"></div>\r
\r
  <!-- Reminder & Notes Panel -->\r
  <div id="side-panel" class="side-panel workspace-panel">\r
    <div class="side-panel-header">\r
      <svg class="ui-icon"><use href="#i-book"></use></svg>\r
      <h3>Reminder & Catatan</h3>\r
      <button class="side-panel-close" onclick="toggleSidePanel()" aria-label="Tutup panel"><svg class="ui-icon"><use href="#i-close"></use></svg></button>\r
    </div>\r
    <div class="side-panel-body">\r
      <!-- Tabs -->\r
      <div class="sp-tabs">\r
        <button class="sp-tab active" onclick="switchTab('reminder',this)"><svg class="ui-icon"><use href="#i-clock"></use></svg> Reminder</button>\r
        <button class="sp-tab" onclick="switchTab('notes',this)"><svg class="ui-icon"><use href="#i-note"></use></svg> Catatan</button>\r
      </div>\r
\r
      <!-- Tab Reminder -->\r
      <div id="tab-reminder">\r
        <div class="sp-form">\r
          <input type="text" id="rem-title" placeholder="Pesan reminder...">\r
          <input type="datetime-local" id="rem-datetime">\r
          <select id="rem-repeat">\r
            <option value="none">Sekali saja</option>\r
            <option value="daily">Setiap hari</option>\r
            <option value="weekly">Setiap minggu</option>\r
          </select>\r
          <button class="sp-submit" onclick="addReminderWeb()"><svg class="ui-icon"><use href="#i-plus"></use></svg> Tambah Reminder</button>\r
        </div>\r
        <div id="reminder-list"></div>\r
\r
        <!-- Setting Jadwal Laporan -->\r
        <hr style="border:none;border-top:1px solid var(--border);margin:12px 0">\r
        <div class="sp-section-title"><svg class="ui-icon"><use href="#i-clock"></use></svg> Jadwal Laporan Otomatis</div>\r
        <div class="sp-form">\r
          <label>Laporan Pagi (WIB)</label>\r
          <input type="time" id="sched-pagi"  value="09:00">\r
          <label>Laporan Malam (WIB)</label>\r
          <input type="time" id="sched-malam" value="18:00">\r
          <button class="sp-submit" id="sched-save-btn" onclick="saveReportSchedule()">Simpan Jadwal</button>\r
        </div>\r
      </div>\r
\r
      <!-- Tab Catatan -->\r
      <div id="tab-notes" style="display:none">\r
        <div class="sp-search">\r
          <input type="text" id="note-search" placeholder="Cari catatan...">\r
          <button class="icon-btn" onclick="searchNotesWeb()" title="Cari catatan" aria-label="Cari catatan"><svg class="ui-icon"><use href="#i-search"></use></svg></button>\r
        </div>\r
        <div class="sp-tag-row">\r
          <span class="sp-tag active" onclick="filterNotes('',this)">Semua</span>\r
          <span class="sp-tag" onclick="filterNotes('server',this)"><svg class="ui-icon"><use href="#i-server"></use></svg> Server</span>\r
          <span class="sp-tag" onclick="filterNotes('config',this)"><svg class="ui-icon"><use href="#i-settings"></use></svg> Config</span>\r
          <span class="sp-tag" onclick="filterNotes('network',this)"><svg class="ui-icon"><use href="#i-globe"></use></svg> Network</span>\r
          <span class="sp-tag" onclick="filterNotes('personal',this)"><svg class="ui-icon"><use href="#i-user"></use></svg> Personal</span>\r
        </div>\r
        <div class="sp-form">\r
          <input type="text"     id="note-title"   placeholder="Judul catatan...">\r
          <textarea              id="note-content"  placeholder="Isi catatan..."></textarea>\r
          <select id="note-tag">\r
            <option value="general">General</option>\r
            <option value="server">Server</option>\r
            <option value="config">Config</option>\r
            <option value="network">Network</option>\r
            <option value="personal">Personal</option>\r
          </select>\r
          <button class="sp-submit" onclick="addNoteWeb()">+ Simpan Catatan</button>\r
        </div>\r
        <div id="notes-list"></div>\r
      </div>\r
    </div>\r
  </div>\r
\r
  <!-- Chat Panel -->\r
  <div id="panel">\r
    <div id="ph">\r
      <div class="ico">TENANG</div>\r
      <div>\r
        <div class="name">SHOREKEEPER</div>\r
        <div class="sub">Asisten Infrastruktur · Nz404</div>\r
      </div>\r
      <div id="dot"></div>\r
      <button id="tts-toggle" onclick="toggleTTS()" title="Audio mati" aria-label="Ubah pengaturan audio"><svg class="ui-icon"><use href="#i-volume-off"></use></svg></button>\r
      <button id="logout-btn" onclick="logout()" title="Logout" aria-label="Keluar"><svg class="ui-icon"><use href="#i-logout"></use></svg></button>\r
    </div>\r
\r
    <div id="qa-panel">\r
      <button id="qa-header" type="button" aria-expanded="true" onclick="toggleQA()">\r
        <div id="qa-title">Menu Cepat</div>\r
        <svg id="qa-toggle-icon" class="ui-icon"><use href="#i-chevron-down"></use></svg>\r
      </button>\r
      <div id="qa-menu">\r
        <div id="qa-categories" role="tablist" aria-label="Kategori menu">\r
          <button class="qa-category active" role="tab" aria-selected="true" data-category="monitoring" onclick="setQACategory('monitoring',this)">Monitoring</button>\r
          <button class="qa-category" role="tab" aria-selected="false" data-category="servers" onclick="setQACategory('servers',this)">Server & Tools</button>\r
          <button class="qa-category" role="tab" aria-selected="false" data-category="personal" onclick="setQACategory('personal',this)">Pribadi</button>\r
        </div>\r
        <div id="qa-grid">\r
          <div class="qa-group" data-category="monitoring" role="tabpanel">\r
            <button class="qa-btn" onclick="quickAction('status',this)"><svg class="ui-icon"><use href="#i-chart"></use></svg> Status</button>\r
            <button class="qa-btn" onclick="quickAction('monitor',this)"><svg class="ui-icon"><use href="#i-shield"></use></svg> Monitor</button>\r
            <button class="qa-btn" onclick="toggleInfrastructurePanel(this)"><svg class="ui-icon"><use href="#i-server"></use></svg> Infrastruktur</button>\r
            <button class="qa-btn" onclick="quickAction('laporan',this)"><svg class="ui-icon"><use href="#i-trend"></use></svg> Laporan</button>\r
            <button class="qa-btn" onclick="toggleUptimePanel()" id="uptime-qa-btn"><svg class="ui-icon"><use href="#i-chart"></use></svg> Uptime</button>\r
            <button class="qa-btn" onclick="togglePingDashboard('host',this)" id="monitoring-qa-btn"><svg class="ui-icon"><use href="#i-shield"></use></svg> Monitoring</button>\r
            <button class="qa-btn" onclick="togglePingDashboard('http',this)" id="web-monitor-qa-btn"><svg class="ui-icon"><use href="#i-globe"></use></svg> Web</button>\r
          </div>\r
          <div class="qa-group" data-category="servers" role="tabpanel" hidden>\r
            <button class="qa-btn" onclick="quickAction('ssh',this)"><svg class="ui-icon"><use href="#i-globe"></use></svg> SSH</button>\r
            <button class="qa-btn" onclick="toggleSSHMaintenance(this)" id="ssh-maintenance-qa-btn"><svg class="ui-icon"><use href="#i-wrench"></use></svg> SSH Maintenance</button>\r
            <button class="qa-btn" onclick="quickAction('proxmox',this)"><svg class="ui-icon"><use href="#i-server"></use></svg> Proxmox</button>\r
            <button class="qa-btn" onclick="toggleDockerPanel()" id="docker-qa-btn"><svg class="ui-icon"><use href="#i-docker"></use></svg> Docker</button>\r
            <button class="qa-btn" onclick="quickAction('troubleshoot',this)"><svg class="ui-icon"><use href="#i-wrench"></use></svg> Troubleshoot</button>\r
            <button class="qa-btn" onclick="toggleProxmoxPanel(this)" id="pve-qa-btn"><svg class="ui-icon"><use href="#i-server"></use></svg> PVE Cluster</button>\r
          </div>\r
          <div class="qa-group" data-category="personal" role="tabpanel" hidden>\r
            <button class="qa-btn" onclick="openSidePanelTab('reminder',this)"><svg class="ui-icon"><use href="#i-clock"></use></svg> Reminder</button>\r
            <button class="qa-btn" onclick="openSidePanelTab('notes',this)"><svg class="ui-icon"><use href="#i-note"></use></svg> Catatan</button>\r
          </div>\r
        </div>\r
      </div>\r
    </div>\r
\r
    <div id="msgs">\r
      <div class="m a">\r
        <div class="sn">Shorekeeper</div>\r
        Sistem telah aktif. Shorekeeper siap membantu menjaga layanan tetap berjalan.\r
      </div>\r
    </div>\r
    <div id="typ"><span></span><span></span><span></span></div>\r
\r
    <div id="expbar">\r
      <button class="expbtn" onclick="triggerExp('blush')" title="Blush"><svg class="ui-icon"><use href="#i-face"></use></svg></button>\r
      <button class="expbtn" onclick="triggerExp('surprised')" title="Kaget"><svg class="ui-icon"><use href="#i-face-surprise"></use></svg></button>\r
      <button class="expbtn" onclick="triggerExp('confused')" title="Bingung"><svg class="ui-icon"><use href="#i-face-think"></use></svg></button>\r
      <button class="expbtn" onclick="triggerExp('heart')" title="Heart"><svg class="ui-icon"><use href="#i-face-heart"></use></svg></button>\r
      <button class="expbtn" onclick="triggerExp('star')" title="Star"><svg class="ui-icon"><use href="#i-star"></use></svg></button>\r
      <button class="expbtn" onclick="triggerExp('angry')" title="Marah"><svg class="ui-icon"><use href="#i-face-angry"></use></svg></button>\r
      <button class="expbtn" onclick="triggerExp('crying')" title="Nangis"><svg class="ui-icon"><use href="#i-face-sad"></use></svg></button>\r
      <button class="expbtn" onclick="triggerExp('cat')" title="Cat"><svg class="ui-icon"><use href="#i-face-cat"></use></svg></button>\r
    </div>\r
\r
    <div id="inp-area">\r
      <button id="mic-btn" onclick="toggleVoice()" title="Input suara" aria-label="Input suara"><svg class="ui-icon"><use href="#i-mic"></use></svg></button>\r
      <textarea id="inp" placeholder="Kirim pesan... (atau /help)" rows="1" inputmode="text" autocomplete="off"></textarea>\r
      <button id="sbtn">\r
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">\r
          <line x1="22" y1="2" x2="11" y2="13"/>\r
          <polygon points="22 2 15 22 11 13 2 9 22 2"/>\r
        </svg>\r
      </button>\r
    </div>\r
  </div>\r
</div>\r
\r
  <div id="infrastructure-panel" class="workspace-panel">\r
    <div class="workspace-header">\r
      <div class="workspace-title">\r
        <svg class="ui-icon"><use href="#i-shield"></use></svg>\r
        <div><h3>Monitoring Infrastruktur</h3><span>SSH Linux · SNMP · MikroTik</span></div>\r
      </div>\r
      <div class="workspace-actions">\r
        <button type="button" onclick="loadInfrastructureDashboard()" title="Muat ulang" aria-label="Muat ulang"><svg class="ui-icon"><use href="#i-refresh"></use></svg></button>\r
        <button type="button" onclick="toggleInfrastructurePanel()" aria-label="Tutup monitoring"><svg class="ui-icon"><use href="#i-close"></use></svg></button>\r
      </div>\r
    </div>\r
    <div class="workspace-content">\r
      <div class="infrastructure-summary" id="infrastructure-summary"></div>\r
      <section class="infrastructure-section">\r
        <div class="infrastructure-section-heading">\r
          <div><h4>Server Linux via SSH</h4><p>Kelola koneksi SSH dan aktifkan pemantauan laporan berkala.</p></div>\r
          <button type="button" class="infrastructure-add" onclick="toggleSSHServerForm()">Tambah server</button>\r
        </div>\r
        <form id="ssh-server-form" class="snmp-device-form" onsubmit="submitSSHServer(event)" hidden>\r
          <label>Alias<input name="alias" maxlength="100" required placeholder="server-production"></label>\r
          <label>Host / IP<input name="host" maxlength="255" required placeholder="server.example.com"></label>\r
          <div class="snmp-form-row">\r
            <label>Port<input name="port" type="number" min="1" max="65535" value="22" required></label>\r
            <label>Username<input name="username" maxlength="100" required autocomplete="username"></label>\r
          </div>\r
          <label>Password SSH<input name="password" type="password" maxlength="255" required autocomplete="new-password"></label>\r
          <div class="snmp-form-actions"><button type="button" onclick="toggleSSHServerForm(false)">Batal</button><button type="submit" class="primary">Uji koneksi & simpan</button></div>\r
          <div id="ssh-server-form-message" role="status"></div>\r
        </form>\r
        <div id="infrastructure-servers"></div>\r
      </section>\r
      <section class="infrastructure-section">\r
        <div class="infrastructure-section-heading">\r
          <div><h4>Perangkat SNMP & MikroTik</h4><p>RouterOS dideteksi otomatis; perangkat harus mengizinkan SNMP read-only.</p></div>\r
          <button type="button" class="infrastructure-add" onclick="toggleSnmpForm()">Tambah perangkat</button>\r
        </div>\r
        <form id="snmp-device-form" class="snmp-device-form" onsubmit="submitSnmpDevice(event)" hidden>\r
          <label>Alias<input name="alias" maxlength="100" required placeholder="router-core"></label>\r
          <label>Host / IP<input name="host" maxlength="255" required placeholder="192.168.1.1"></label>\r
          <div class="snmp-form-row">\r
            <label>Port<input name="port" type="number" min="1" max="65535" value="161" required></label>\r
            <label>Versi<select name="version" onchange="updateSnmpFormVersion(this.value)"><option value="v2c">SNMP v2c</option><option value="v3">SNMP v3</option></select></label>\r
          </div>\r
          <div id="snmp-v2-fields"><label>Community (read-only)<input name="community" type="password" maxlength="500" autocomplete="new-password"></label></div>\r
          <div id="snmp-v3-fields" hidden>\r
            <label>Username<input name="v3_user" maxlength="100" autocomplete="off"></label>\r
            <div class="snmp-form-row">\r
              <label>Auth<select name="auth_protocol"><option value="sha">SHA</option><option value="sha256">SHA-256</option></select></label>\r
              <label>Privacy<select name="priv_protocol"><option value="aes">AES</option><option value="aes256">AES-256</option></select></label>\r
            </div>\r
            <label>Auth key<input name="auth_key" type="password" maxlength="500" autocomplete="new-password"></label>\r
            <label>Privacy key<input name="priv_key" type="password" maxlength="500" autocomplete="new-password"></label>\r
          </div>\r
          <div class="snmp-form-actions"><button type="button" onclick="toggleSnmpForm(false)">Batal</button><button type="submit" class="primary">Uji koneksi & simpan</button></div>\r
          <div id="snmp-form-message" role="status"></div>\r
        </form>\r
        <div id="infrastructure-snmp"></div>\r
      </section>\r
      <section class="infrastructure-section">\r
        <div class="infrastructure-section-heading"><div><h4>Laporan monitor</h4><p>Metrik terbaru yang sama dengan laporan monitor Telegram.</p></div></div>\r
        <pre id="infrastructure-report" class="infrastructure-report">Memuat laporan...</pre>\r
      </section>\r
    </div>\r
  </div>\r
\r
\r
  <!-- Modal Tambah Cluster Proxmox -->\r
  <div id="pve-modal" style="display:none;position:fixed;inset:0;background:rgba(0,0,0,.7);z-index:1000;align-items:center;justify-content:center">\r
    <div style="background:var(--bg-panel);border:1px solid var(--border);border-radius:14px;width:min(420px,92vw);padding:24px;position:relative">\r
      <div style="display:flex;align-items:center;gap:10px;margin-bottom:18px">\r
        <svg class="ui-icon ui-icon-lg"><use href="#i-server"></use></svg>\r
        <h3 style="margin:0;font-size:15px;color:var(--accent)">Tambah Cluster Proxmox</h3>\r
        <button onclick="closePveModal()" class="modal-close" aria-label="Tutup"><svg class="ui-icon"><use href="#i-close"></use></svg></button>\r
      </div>\r
      <!-- Progress bar -->\r
      <div id="pve-progress" style="display:flex;gap:4px;margin-bottom:18px">\r
        <div class="pve-step-dot active" data-step="1"></div>\r
        <div class="pve-step-dot" data-step="2"></div>\r
        <div class="pve-step-dot" data-step="3"></div>\r
        <div class="pve-step-dot" data-step="4"></div>\r
        <div class="pve-step-dot" data-step="5"></div>\r
      </div>\r
      <!-- Steps -->\r
      <div id="pve-step-1" class="pve-step">\r
        <label class="pve-label">Nama Cluster <span style="color:var(--text-muted);font-size:11px">(huruf, angka, tanda -)</span></label>\r
        <input id="pve-name" type="text" class="pve-input" placeholder="Contoh: rumah, kantor, vps-1" autocomplete="off">\r
      </div>\r
      <div id="pve-step-2" class="pve-step" style="display:none">\r
        <label class="pve-label">IP / Hostname Proxmox</label>\r
        <input id="pve-host" type="text" class="pve-input" placeholder="Contoh: 192.168.1.100" autocomplete="off">\r
      </div>\r
      <div id="pve-step-3" class="pve-step" style="display:none">\r
        <label class="pve-label">Port <span style="color:var(--text-muted);font-size:11px">(default: 8006)</span></label>\r
        <input id="pve-port" type="number" class="pve-input" placeholder="8006" value="8006" autocomplete="off">\r
      </div>\r
      <div id="pve-step-4" class="pve-step" style="display:none">\r
        <label class="pve-label">User@Realm</label>\r
        <input id="pve-user" type="text" class="pve-input" placeholder="root@pam" value="root@pam" autocomplete="off">\r
      </div>\r
      <div id="pve-step-5" class="pve-step" style="display:none">\r
        <label class="pve-label">API Token Secret <span style="color:var(--text-muted);font-size:11px">(Token Name harus: shorekeeper)</span></label>\r
        <input id="pve-secret" type="password" class="pve-input" placeholder="Token secret dari Proxmox" autocomplete="off">\r
        <div id="pve-summary" style="margin-top:10px;padding:10px;background:var(--bg-btn);border-radius:8px;font-size:12px;color:var(--text-sec);line-height:1.8"></div>\r
      </div>\r
      <!-- Error -->\r
      <div id="pve-error" style="display:none;color:#e05555;font-size:12px;margin:8px 0;padding:8px 12px;background:rgba(224,85,85,.1);border-radius:6px;border-left:3px solid #e05555"></div>\r
      <!-- Buttons -->\r
      <div style="display:flex;gap:8px;margin-top:16px">\r
        <button id="pve-back-btn" onclick="pveWizardBack()" style="display:none;flex:1;background:none;border:1px solid var(--border);color:var(--text-sec);padding:9px;border-radius:8px;cursor:pointer"><svg class="ui-icon"><use href="#i-back"></use></svg> Kembali</button>\r
        <button id="pve-next-btn" onclick="pveWizardNext()" style="flex:1;background:var(--accent-dim);border:1px solid var(--accent);color:var(--accent);padding:9px;border-radius:8px;cursor:pointer;font-weight:500">Lanjut</button>\r
      </div>\r
    </div>\r
  </div>\r
\r
</body>\r
</html>`,xl=["innerHTML"],_l={__name:"App",setup(e){const t=new DOMParser().parseFromString(yl,"text/html");t.querySelectorAll("script").forEach(s=>s.remove());const n=t.body.innerHTML;return hr(()=>{document.body.className=t.body.className;const s=document.createElement("script");s.src="/app.js",document.body.appendChild(s)}),(s,r)=>(Co(),Eo("div",{innerHTML:tr(n)},null,8,xl))}};window.loadShorekeeper3D=async()=>{const{createShorekeeper3D:e}=await Vr(async()=>{const{createShorekeeper3D:t}=await import("./model3d-DmIhf-SV.js");return{createShorekeeper3D:t}},[]);return e};vl(_l).mount("#vue-root");
