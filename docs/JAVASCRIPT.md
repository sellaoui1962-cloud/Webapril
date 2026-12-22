# JavaScript (0.7.2)
Engine: Boa, behind `awv_js::Runtime`. Partial DOM: query, create and modify
nodes, `innerHTML`, classes, inline styles, events, short timers, promises,
in-memory storage, text fields and GET forms.

Missing: `fetch`/XHR, modules, cookies, history API, canvas, layout
measurements and most browser APIs. Timers run during load and after input only.
Scripts run on the UI thread; loops and recursion are limited, memory is not.
Many large sites will not work.
