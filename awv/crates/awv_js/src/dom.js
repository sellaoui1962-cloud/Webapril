'use strict';
var __nodes = [], __timers = [], __nav = '', __alert = '', __now = 0;
var __void = /^(area|base|br|col|embed|hr|img|input|link|meta|source|track|wbr)$/;
function __esc(s) { return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;'); }
class Node {
  constructor(type, name) {
    this.nodeType = type; this.nodeName = name; this.childNodes = []; this.parentNode = null;
    this.attrs = {}; this.data = ''; this.__on = {}; this.__id = __nodes.length; __nodes.push(this);
  }
  get tagName() { return this.nodeName; }
  get localName() { return this.nodeName.toLowerCase(); }
  get parentElement() { return this.parentNode && this.parentNode.nodeType === 1 ? this.parentNode : null; }
  get children() { return this.childNodes.filter(function (c) { return c.nodeType === 1; }); }
  get firstChild() { return this.childNodes[0] || null; }
  get lastChild() { return this.childNodes[this.childNodes.length - 1] || null; }
  get nextSibling() { var p = this.parentNode; return p ? p.childNodes[p.childNodes.indexOf(this) + 1] || null : null; }
  removeChild(c) { var i = this.childNodes.indexOf(c); if (i >= 0) { this.childNodes.splice(i, 1); c.parentNode = null; } return c; }
  insertBefore(c, ref) {
    for (var p = this; p; p = p.parentNode) if (p === c) throw new Error('cycle');
    if (c.nodeType === 11) { c.childNodes.slice().forEach(function (k) { this.insertBefore(k, ref); }, this); return c; }
    if (c === ref) return c;
    if (c.parentNode) c.parentNode.removeChild(c);
    var i = ref ? this.childNodes.indexOf(ref) : -1;
    if (i < 0) this.childNodes.push(c); else this.childNodes.splice(i, 0, c);
    c.parentNode = this; return c;
  }
  appendChild(c) { return this.insertBefore(c, null); }
  replaceChild(n, old) { this.insertBefore(n, old); this.removeChild(old); return old; }
  append() { for (var a of arguments) this.appendChild(typeof a === 'object' ? a : document.createTextNode(a)); }
  remove() { if (this.parentNode) this.parentNode.removeChild(this); }
  __all() {
    var out = [], stack = this.childNodes.slice().reverse();
    while (stack.length) { var n = stack.pop(); out.push(n); for (var i = n.childNodes.length - 1; i >= 0; i--) stack.push(n.childNodes[i]); }
    return out;
  }
  get textContent() { return this.nodeType === 3 ? this.data : this.__all().filter(function (n) { return n.nodeType === 3; }).map(function (n) { return n.data; }).join(''); }
  set textContent(v) {
    if (this.nodeType === 3) { this.data = String(v); return; }
    this.childNodes.forEach(function (c) { c.parentNode = null; }); this.childNodes = [];
    if (v !== null && v !== '') this.appendChild(document.createTextNode(v));
  }
  get innerText() { return this.textContent; }
  set innerText(v) { this.textContent = v; }
  get innerHTML() { return this.childNodes.map(function (c) { return __serialize(c, false); }).join(''); }
  set innerHTML(v) { this.textContent = ''; __build(JSON.parse(__parse(String(v))), this); }
  getAttribute(n) { n = n.toLowerCase(); return Object.prototype.hasOwnProperty.call(this.attrs, n) ? this.attrs[n] : null; }
  setAttribute(n, v) { this.attrs[n.toLowerCase()] = String(v); }
  removeAttribute(n) { delete this.attrs[n.toLowerCase()]; }
  hasAttribute(n) { return this.getAttribute(n) !== null; }
  get id() { return this.attrs.id || ''; } set id(v) { this.setAttribute('id', v); }
  get className() { return this.attrs['class'] || ''; } set className(v) { this.setAttribute('class', v); }
  get href() { return this.attrs.href || ''; } set href(v) { this.setAttribute('href', v); }
  get src() { return this.attrs.src || ''; } set src(v) { this.setAttribute('src', v); }
  get type() { return (this.attrs.type || '').toLowerCase(); } set type(v) { this.setAttribute('type', v); }
  get name() { return this.attrs.name || ''; }
  get value() { return this.__value !== undefined ? this.__value : this.nodeName === 'TEXTAREA' ? this.textContent : this.attrs.value || ''; }
  set value(v) { this.__value = String(v); }
  get checked() { return this.hasAttribute('checked'); }
  set checked(v) { if (v) this.setAttribute('checked', ''); else this.removeAttribute('checked'); }
  get classList() {
    var el = this, list = function () { return el.className.split(/\s+/).filter(Boolean); };
    var api = {
      contains: function (c) { return list().includes(c); },
      add: function () { var l = list(); for (var c of arguments) if (!l.includes(c)) l.push(c); el.className = l.join(' '); },
      remove: function () { var a = Array.from(arguments); el.className = list().filter(function (c) { return !a.includes(c); }).join(' '); },
      toggle: function (c, force) { var on = force === undefined ? !api.contains(c) : !!force; if (on) api.add(c); else api.remove(c); return on; }
    };
    return api;
  }
  get style() {
    var el = this;
    var read = function () {
      var o = {};
      (el.attrs.style || '').split(';').forEach(function (p) { var i = p.indexOf(':'); if (i > 0) o[p.slice(0, i).trim()] = p.slice(i + 1).trim(); });
      return o;
    };
    var css = function (k) { return String(k).replace(/[A-Z]/g, function (m) { return '-' + m.toLowerCase(); }); };
    var write = function (k, v) { var o = read(); o[css(k)] = v; el.attrs.style = Object.keys(o).filter(function (n) { return o[n] !== ''; }).map(function (n) { return n + ':' + o[n]; }).join(';'); };
    return new Proxy({}, {
      get: function (_, k) { if (k === 'setProperty') return write; if (k === 'cssText') return el.attrs.style || ''; return read()[css(k)] || ''; },
      set: function (_, k, v) { if (k === 'cssText') el.attrs.style = String(v); else write(k, String(v)); return true; }
    });
  }
  querySelectorAll(sel) {
    var groups = String(sel).split(',').map(function (g) { return g.trim().split(/\s*>\s*|\s+/); });
    var one = function (n, s) {
      var parts = s.match(/^[a-zA-Z0-9*-]+|[#.][\w-]+|\[[^\]]+\]/g);
      if (!parts || parts.join('') !== s) return false;
      return parts.every(function (p) {
        if (p[0] === '#') return n.id === p.slice(1);
        if (p[0] === '.') return n.classList.contains(p.slice(1));
        if (p[0] === '[') { var m = p.slice(1, -1).split('='); return m.length < 2 ? n.hasAttribute(m[0]) : n.getAttribute(m[0]) === m[1].replace(/^["']|["']$/g, ''); }
        return p === '*' || n.localName === p.toLowerCase();
      });
    };
    return this.__all().filter(function (n) {
      return n.nodeType === 1 && groups.some(function (g) {
        if (!one(n, g[g.length - 1])) return false;
        var i = g.length - 2;
        for (var p = n.parentElement; p && i >= 0; p = p.parentElement) if (one(p, g[i])) i--;
        return i < 0;
      });
    });
  }
  querySelector(s) { return this.querySelectorAll(s)[0] || null; }
  getElementById(id) { return this.__all().find(function (n) { return n.attrs.id === id; }) || null; }
  getElementsByTagName(t) { return this.querySelectorAll(t); }
  getElementsByClassName(c) { return this.__all().filter(function (n) { return n.nodeType === 1 && n.classList.contains(c); }); }
  closest(s) { var found = document.querySelectorAll(s); for (var p = this; p; p = p.parentElement) if (found.includes(p)) return p; return null; }
  addEventListener(t, f) { (this.__on[t] = this.__on[t] || []).push(f); }
  removeEventListener(t, f) { this.__on[t] = (this.__on[t] || []).filter(function (g) { return g !== f; }); }
  dispatchEvent(e) {
    e.target = e.target || this;
    for (var n = this; n && !e.__stop; n = n === document ? globalThis : n.parentNode) {
      e.currentTarget = n;
      var list = (n.__on && n.__on[e.type] || []).slice();
      if (typeof n['on' + e.type] === 'function') list.push(n['on' + e.type]);
      else if (n.attrs && n.attrs['on' + e.type]) list.push(new Function('event', n.attrs['on' + e.type]));
      for (var f of list) { try { if ((typeof f === 'function' ? f.call(n, e) : f.handleEvent(e)) === false) e.preventDefault(); } catch (x) {} }
    }
    return !e.defaultPrevented;
  }
  focus() {} blur() {}
  click() { __click(this.__id); }
  submit() { __send(this, null); }
}
class Event {
  constructor(type) { this.type = type; this.defaultPrevented = false; }
  preventDefault() { this.defaultPrevented = true; }
  stopPropagation() { this.__stop = true; }
}
var document = new Node(9, '#document');
document.createElement = function (t) { return new Node(1, String(t).toUpperCase()); };
document.createTextNode = function (t) { var n = new Node(3, '#text'); n.data = String(t); return n; };
document.createDocumentFragment = function () { return new Node(11, '#fragment'); };
document.write = function (h) { var box = document.createElement('div'); box.innerHTML = h; (document.body || document).append.apply(document.body || document, box.childNodes.slice()); };
document.readyState = 'loading';
document.cookie = '';
for (let name of ['body', 'head']) Object.defineProperty(document, name, { get: function () { return document.querySelector(name); } });
Object.defineProperty(document, 'documentElement', { get: function () { return document.querySelector('html'); } });
function __build(list, root) {
  var made = [];
  for (var item of list) {
    var n = item.length === 2 ? document.createTextNode(item[1]) : document.createElement(item[1]);
    if (item.length > 2) n.attrs = item[2];
    made.push(n);
    (item[0] < 0 ? root : made[item[0]]).appendChild(n);
  }
}
function __serialize(root, forScreen) {
  var out = '', stack = [root];
  while (stack.length) {
    var n = stack.pop();
    if (typeof n === 'string') { out += n; continue; }
    if (n.nodeType === 3) { var p = n.parentNode && n.parentNode.nodeName; out += p === 'STYLE' ? n.data : __esc(n.data); continue; }
    if (n.nodeType !== 1) { for (var i = n.childNodes.length - 1; i >= 0; i--) stack.push(n.childNodes[i]); continue; }
    var tag = n.localName, attrs = '';
    if (forScreen && (tag === 'script' || tag === 'noscript')) continue;
    for (var k in n.attrs) if (/^[^\s"'<>\/=]+$/.test(k) && k !== 'data-awv') attrs += ' ' + k + '="' + __esc(n.attrs[k]) + '"';
    if (forScreen) {
      attrs += ' data-awv="' + n.__id + '"';
      if (tag === 'input' || tag === 'textarea') {
        var t = n.type;
        if (t === 'hidden') continue;
        var button = /^(submit|button|reset|image|checkbox|radio)$/.test(t);
        var label = t === 'checkbox' || t === 'radio' ? (n.checked ? '☑' : '☐') : button ? n.value || 'OK'
          : n.value ? (t === 'password' ? '••••••' : n.value) : n.getAttribute('placeholder') || '\u00a0'.repeat(20);
        var as = button ? 'awv-button' : 'awv-field';
        out += '<' + as + attrs + '>' + __esc(label) + '</' + as + '>';
        continue;
      }
    }
    if (!/^[a-z][a-z0-9-]*$/.test(tag)) continue;
    out += '<' + tag + attrs + '>';
    if (__void.test(tag)) continue;
    stack.push('</' + tag + '>');
    for (var j = n.childNodes.length - 1; j >= 0; j--) stack.push(n.childNodes[j]);
  }
  return out;
}
function __isField(n) { return n.nodeName === 'TEXTAREA' || (n.nodeName === 'INPUT' && !/^(submit|button|reset|image|checkbox|radio|hidden)$/.test(n.type)); }
function __field(id) { var n = __nodes[id]; return n && __isField(n) ? '=' + n.value : ''; }
function __send(form, button) {
  if ((form.getAttribute('method') || 'get').toLowerCase() !== 'get') { __alert = 'POST forms are not supported'; return; }
  var pairs = form.__all().filter(function (n) {
    if (!n.name || !/^(INPUT|TEXTAREA)$/.test(n.nodeName) || n.type === 'password') return false;
    if (/^(submit|button|reset|image)$/.test(n.type)) return n === button;
    return !/^(checkbox|radio)$/.test(n.type) || n.checked;
  }).map(function (n) { return encodeURIComponent(n.name) + '=' + encodeURIComponent(n.value || (n.type === 'checkbox' ? 'on' : '')); });
  __nav = (form.getAttribute('action') || location.href).split(/[?#]/)[0] + '?' + pairs.join('&');
}
function __click(id) {
  var n = __nodes[id];
  if (!n) return;
  if (n.type === 'checkbox' || n.type === 'radio') n.checked = n.type === 'radio' || !n.checked;
  if (!n.dispatchEvent(new Event('click'))) return;
  for (var p = n; p; p = p.parentElement) {
    if (p.nodeName === 'A' && p.href) { if (!/^(#|javascript:)/i.test(p.href)) __nav = p.href; return; }
    if ((p.nodeName === 'BUTTON' && p.type !== 'button') || p.type === 'submit') {
      var form = p.closest('form');
      if (form && form.dispatchEvent(new Event('submit'))) __send(form, p);
      return;
    }
  }
}
function __input(id, text) {
  var n = __nodes[id];
  if (!n) return;
  n.value = text;
  n.dispatchEvent(new Event('input'));
  n.dispatchEvent(new Event('change'));
  var form = n.closest('form');
  if (form && form.querySelectorAll('input').filter(__isField).length === 1 && form.dispatchEvent(new Event('submit'))) __send(form, null);
  __run();
}
function setTimeout(f, ms) { if (__timers.length < 200) __timers.push({ f: f, at: __now + (+ms || 0), id: __nodes.length + __timers.length + 1 }); return __timers.length ? __timers[__timers.length - 1].id : 0; }
function setInterval(f, ms) { return setTimeout(f, ms); }
function clearTimeout(id) { __timers = __timers.filter(function (t) { return t.id !== id; }); }
var clearInterval = clearTimeout, requestAnimationFrame = function (f) { return setTimeout(f, 16); };
function __run() {
  for (var i = 0; i < 100 && __timers.length; i++) {
    __timers.sort(function (a, b) { return a.at - b.at; });
    if (__timers[0].at > __now + 3000) break;
    var t = __timers.shift(); __now = t.at;
    try { if (typeof t.f === 'function') t.f(); } catch (x) {}
  }
}
function __ready() {
  document.readyState = 'interactive';
  document.dispatchEvent(new Event('DOMContentLoaded'));
  document.readyState = 'complete';
  var load = new Event('load');
  (globalThis.__on.load || []).concat(globalThis.onload ? [globalThis.onload] : []).forEach(function (f) { try { f.call(globalThis, load); } catch (x) {} });
  __run();
}
var window = globalThis, self = globalThis;
globalThis.__on = {};
globalThis.addEventListener = Node.prototype.addEventListener;
globalThis.removeEventListener = Node.prototype.removeEventListener;
function alert(m) { __alert = String(m); }
var console = { log: function () {}, warn: function () {}, error: function () {}, info: function () {}, debug: function () {} };
var navigator = { userAgent: 'AprilWebView/0.7', language: 'ar' };
var __store = new Map();
var localStorage = { getItem: function (k) { return __store.has(k) ? __store.get(k) : null; }, setItem: function (k, v) { __store.set(k, String(v)); }, removeItem: function (k) { __store.delete(k); }, clear: function () { __store.clear(); } };
var sessionStorage = localStorage;
function __location(url) {
  var go = function (v) { __nav = String(v); };
  var loc = { get href() { return url; }, set href(v) { go(v); }, assign: go, replace: go, reload: function () {}, toString: function () { return url; } };
  var m = url.match(/^(\w+:)\/\/([^\/?#]*)([^?#]*)(\?[^#]*)?(#.*)?$/) || [];
  loc.protocol = m[1] || ''; loc.host = loc.hostname = m[2] || ''; loc.pathname = m[3] || '/'; loc.search = m[4] || ''; loc.hash = m[5] || '';
  Object.defineProperty(globalThis, 'location', { get: function () { return loc; }, set: go, configurable: true });
  document.location = loc;
}
