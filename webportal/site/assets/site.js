/* Mortal Warcraft — shared site behaviour (no build step). */
(function () {
  'use strict';

  // ---- mobile menu ----
  var menuBtn = document.querySelector('[data-menu-btn]');
  var mobileNav = document.querySelector('[data-mobile-nav]');
  if (menuBtn && mobileNav) {
    menuBtn.addEventListener('click', function () {
      var open = mobileNav.classList.toggle('open');
      menuBtn.setAttribute('aria-expanded', open ? 'true' : 'false');
      menuBtn.textContent = open ? '\u2715' : '\u2630';
    });
    mobileNav.querySelectorAll('a').forEach(function (a) {
      a.addEventListener('click', function () {
        mobileNav.classList.remove('open');
        menuBtn.setAttribute('aria-expanded', 'false');
        menuBtn.textContent = '\u2630';
      });
    });
  }

  // ---- reveal on scroll ----
  var reveals = document.querySelectorAll('.reveal');
  if ('IntersectionObserver' in window && reveals.length) {
    var io = new IntersectionObserver(function (entries) {
      entries.forEach(function (e) {
        if (e.isIntersecting) {
          e.target.classList.add('in');
          io.unobserve(e.target);
        }
      });
    }, { threshold: 0.08, rootMargin: '0px 0px -40px 0px' });
    reveals.forEach(function (el) { io.observe(el); });
  } else {
    reveals.forEach(function (el) { el.classList.add('in'); });
  }

  // ---- helpers ----
  function fmtBytes(n) {
    if (!n || isNaN(n)) return '—';
    if (n >= 1e9) return (n / 1e9).toFixed(2) + ' GB';
    if (n >= 1e6) return (n / 1e6).toFixed(1) + ' MB';
    if (n >= 1e3) return (n / 1e3).toFixed(0) + ' KB';
    return n + ' B';
  }
  function fmtDate(s) {
    if (!s) return '—';
    var d = new Date(s);
    if (isNaN(d.getTime())) return s;
    return d.toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: 'numeric' });
  }
  function setText(sel, text) {
    document.querySelectorAll(sel).forEach(function (el) { el.textContent = text; });
  }
  function setStatus(sel, ok, label) {
    document.querySelectorAll(sel).forEach(function (el) {
      var dot = el.querySelector('.dot');
      if (dot) {
        dot.classList.remove('ok', 'bad');
        dot.classList.add(ok ? 'ok' : 'bad');
      }
      if (label) el.textContent = label;
    });
  }

  // ---- live: Mortal dashboard ----
  var realmBits = document.querySelectorAll('[data-realm-strongholds]');
  if (realmBits.length) {
    fetch('/atlas/api/v1/dashboard')
      .then(function (r) { if (!r.ok) throw new Error('http ' + r.status); return r.json(); })
      .then(function (d) {
        var tc = d.territory_control || {};
        setText('[data-realm-strongholds]', String(tc.total || 0));
        setText('[data-realm-horde]', String(tc.horde || 0));
        setText('[data-realm-alliance]', String(tc.alliance || 0));
        setText('[data-realm-free]', String(tc.independent || 0));
        var bossEl = document.querySelector('[data-realm-boss]');
        if (bossEl) bossEl.textContent = d.active_bosses && d.active_bosses.length
          ? d.active_bosses[0].boss_name
          : 'None prowling';
        setStatus('[data-realm-status]', true, 'Mortal · Online');
      })
      .catch(function () {
        setStatus('[data-realm-status]', false, 'Mortal · Cached');
      });
  }

  // ---- live: Survivors manifest ----
  if (document.querySelector('[data-survivors-version]')) {
    fetch('/mw/survivors/latest.json', { cache: 'no-store' })
      .then(function (r) { if (!r.ok) throw new Error('http ' + r.status); return r.json(); })
      .then(function (m) {
        setText('[data-survivors-version]', m.version || '—');
        setText('[data-survivors-size]', fmtBytes(m.size));
        setText('[data-survivors-built]', fmtDate(m.built));
        setText('[data-survivors-target]', m.target || '—');
        setText('[data-survivors-notes]', m.notes || '');
        var dl = document.querySelectorAll('[data-survivors-download]');
        dl.forEach(function (a) { if (m.url) a.href = m.url; });
        var sha = document.querySelector('[data-survivors-sha]');
        if (sha && m.sha256) sha.textContent = m.sha256.slice(0, 16) + '\u2026';
      })
      // On failure keep the server-rendered defaults (0.3.0 etc.) — no alarming text.
      .catch(function () {});
  }

  // ---- live: Windows builds ----
  // Buttons ship hidden and appear only once a Windows manifest is published, so a missing build
  // never leaves a dead link. A missing manifest may come back as the site's HTML fallback, which
  // fails r.json() and is treated the same as a 404.
  function showWindows(selector, manifestUrl, fallbackUrl) {
    var els = document.querySelectorAll(selector);
    if (!els.length) return;
    fetch(manifestUrl, { cache: 'no-store' })
      .then(function (r) { if (!r.ok) throw new Error('http ' + r.status); return r.json(); })
      .then(function (m) {
        if (!m || !m.sha256 || (m.target && m.target.indexOf('windows') !== 0)) return;
        els.forEach(function (a) {
          a.href = m.url || fallbackUrl;
          a.title = 'Windows x86_64 \u00b7 ' + (m.version || '');
          a.hidden = false;
        });
      })
      .catch(function () {});
  }
  showWindows('[data-windows-survivors]', '/mw/survivors/latest-windows.json',
    'https://downloads.mortalwarcraft.cc/downloads/dev/warcraft-survivors-windows-x86_64.exe');
  showWindows('[data-windows-launcher]', '/mw/launcher/latest-windows.json',
    'https://downloads.mortalwarcraft.cc/downloads/dev/mortal-launcher-windows-x86_64.exe');

  // ---- live: relay ----
  var relayBits = document.querySelectorAll('[data-relay-status]');
  if (relayBits.length) {
    fetch('https://relay.mortalwarcraft.cc/health', { mode: 'cors' })
      .then(function (r) { if (!r.ok) throw new Error('http ' + r.status); return r.json(); })
      .then(function (h) {
        if (h.status === 'ok') {
          setText('[data-relay-port]', h.port ? String(h.port) : '7070');
        }
      })
      // If the health endpoint is unreachable, keep the server-rendered default.
      .catch(function () {});
  }

  // ---- shop preview ----
  var shopList = document.querySelector('[data-shop-items]');
  if (shopList) {
    fetch('/api/v1/shop')
      .then(function (r) { if (!r.ok) throw new Error('http ' + r.status); return r.json(); })
      .then(function (data) {
        var items = (data.items || []).slice(0, 4);
        shopList.innerHTML = '';
        if (!items.length) {
          shopList.innerHTML = '<div class="shop-item"><span>Catalog warming up\u2026</span></div>';
          return;
        }
        items.forEach(function (item) {
          var row = document.createElement('div');
          row.className = 'shop-item';
          var name = document.createElement('span');
          name.textContent = item.name;
          name.title = item.description || '';
          var price = document.createElement('span');
          price.className = 'price';
          price.textContent = item.price + ' Mortal';
          row.appendChild(name);
          row.appendChild(price);
          shopList.appendChild(row);
        });
      })
      .catch(function () {
        shopList.innerHTML = '<div class="shop-item"><span>Catalog warming up\u2026</span></div>';
      });
  }

  // ---- embers ----
  var emberBox = document.querySelector('[data-embers]');
  if (emberBox) {
    for (var i = 0; i < 14; i++) {
      var s = document.createElement('span');
      s.className = 'ember';
      s.style.left = (Math.random() * 100).toFixed(2) + '%';
      s.style.animationDuration = (7 + Math.random() * 9).toFixed(1) + 's';
      s.style.animationDelay = (-Math.random() * 12).toFixed(1) + 's';
      s.style.width = s.style.height = (2 + Math.random() * 2).toFixed(1) + 'px';
      emberBox.appendChild(s);
    }
  }

  // ---- year ----
  document.querySelectorAll('[data-year]').forEach(function (el) {
    el.textContent = String(new Date().getFullYear());
  });
})();
