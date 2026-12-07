/* ============================================================================
   AquaSense V6 — Aquatic Liquid-Glass Droplet Cursor & Surface Light Engine
   Fine-pointer desktop only • Pooled rAF loop (sleeps when idle)
   Graceful native fallback • Touch-safe • Reduced-motion compliant
   ============================================================================ */

(function () {
  'use strict';

  const FINE_MQ = window.matchMedia && window.matchMedia('(hover: hover) and (pointer: fine)');
  const REDUCED_MQ = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)');

  function isDisabled() {
    if (!FINE_MQ || !FINE_MQ.matches) return true;
    if (REDUCED_MQ && REDUCED_MQ.matches) return true;
    if (document.documentElement.getAttribute('data-reduce-motion') === 'true') return true;
    return false;
  }

  class AquaticCursorEngine {
    constructor() {
      this.active = false;
      this.rafId = 0;
      this.visible = false;

      // Target pointer & smoothed inertial droplet coordinates
      this.tx = -100;
      this.ty = -100;
      this.x = -100;
      this.y = -100;
      this.hx = -100;
      this.hy = -100;
      this.vx = 0;
      this.vy = 0;

      this.state = 'default'; // default | button | link | aquarium | text
      this.hoveredCard = null;
      this.lastBubbleTs = 0;
      this.bubbleIdx = 0;
      this.rippleIdx = 0;

      this.root = null;
      this.drop = null;
      this.halo = null;
      this.bubbles = [];
      this.ripples = [];

      this.onMove = this.onMove.bind(this);
      this.onDown = this.onDown.bind(this);
      this.onLeave = this.onLeave.bind(this);
      this.onEnter = this.onEnter.bind(this);
      this.onTouch = this.onTouch.bind(this);
      this.onEnvChange = this.onEnvChange.bind(this);
      this.tick = this.tick.bind(this);

      this.observeEnvironment();
      this.syncActiveState();
    }

    observeEnvironment() {
      if (FINE_MQ && FINE_MQ.addEventListener) FINE_MQ.addEventListener('change', this.onEnvChange);
      if (REDUCED_MQ && REDUCED_MQ.addEventListener) REDUCED_MQ.addEventListener('change', this.onEnvChange);

      this.attrObs = new MutationObserver(this.onEnvChange);
      this.attrObs.observe(document.documentElement, {
        attributes: true,
        attributeFilter: ['data-reduce-motion'],
      });

      window.addEventListener('touchstart', this.onTouch, { passive: true, once: true });
      window.addEventListener('beforeunload', () => this.teardown());
    }

    onTouch() {
      this.disable();
    }

    onEnvChange() {
      this.syncActiveState();
    }

    syncActiveState() {
      if (isDisabled()) {
        this.disable();
      } else {
        this.enable();
      }
    }

    enable() {
      if (this.active) return;
      try {
        this.buildDom();
        document.documentElement.classList.add('aq-custom-cursor');
        window.addEventListener('pointermove', this.onMove, { passive: true });
        window.addEventListener('pointerdown', this.onDown, { passive: true });
        document.addEventListener('mouseleave', this.onLeave, { passive: true });
        document.addEventListener('mouseenter', this.onEnter, { passive: true });
        this.active = true;
      } catch (_) {
        this.disable();
      }
    }

    disable() {
      if (!this.active && !this.root) return;
      this.active = false;
      cancelAnimationFrame(this.rafId);
      this.rafId = 0;
      document.documentElement.classList.remove('aq-custom-cursor');
      window.removeEventListener('pointermove', this.onMove);
      window.removeEventListener('pointerdown', this.onDown);
      document.removeEventListener('mouseleave', this.onLeave);
      document.removeEventListener('mouseenter', this.onEnter);
      if (this.root && this.root.parentNode) {
        this.root.parentNode.removeChild(this.root);
      }
      this.root = null;
      this.drop = null;
      this.halo = null;
      this.bubbles = [];
      this.ripples = [];
    }

    teardown() {
      this.disable();
      if (this.attrObs) this.attrObs.disconnect();
      if (FINE_MQ && FINE_MQ.removeEventListener) FINE_MQ.removeEventListener('change', this.onEnvChange);
      if (REDUCED_MQ && REDUCED_MQ.removeEventListener) REDUCED_MQ.removeEventListener('change', this.onEnvChange);
    }

    buildDom() {
      if (this.root) return;
      const root = document.createElement('div');
      root.id = 'aq-cursor-root';
      root.setAttribute('aria-hidden', 'true');

      // Subtle pooled micro-bubbles (max 6)
      for (let i = 0; i < 6; i++) {
        const b = document.createElement('span');
        b.className = 'aq-cursor-bubble';
        root.appendChild(b);
        this.bubbles.push(b);
      }

      // Pooled water click ripples (max 3)
      for (let i = 0; i < 3; i++) {
        const r = document.createElement('span');
        r.className = 'aq-cursor-ripple';
        root.appendChild(r);
        this.ripples.push(r);
      }

      const halo = document.createElement('div');
      halo.className = 'aq-cursor-halo';
      root.appendChild(halo);

      const drop = document.createElement('div');
      drop.className = 'aq-cursor-drop';
      root.appendChild(drop);

      document.body.appendChild(root);
      this.root = root;
      this.drop = drop;
      this.halo = halo;
    }

    classifyTarget(target) {
      if (!target || !(target instanceof Element)) return 'default';
      if (target.closest('input, textarea, select, [contenteditable="true"]')) return 'text';
      if (target.closest('button, .btn, .switch, .tab-btn, .day-pill, .icon-btn, .avatar-pill')) return 'button';
      if (target.closest('a, .nav-item')) return 'link';
      if (target.closest('.aquarium-stage, .aq-live-canvas')) return 'aquarium';
      return 'default';
    }

    onMove(ev) {
      if (!this.active || ev.pointerType === 'touch') return;

      const firstMove = !this.visible;
      this.tx = ev.clientX;
      this.ty = ev.clientY;

      if (firstMove) {
        this.x = this.tx;
        this.y = this.ty;
        this.hx = this.tx;
        this.hy = this.ty;
        this.visible = true;
        if (this.root) this.root.classList.add('is-visible');
      }

      const nextState = this.classifyTarget(ev.target);
      if (nextState !== this.state) {
        this.state = nextState;
        if (this.root) this.root.setAttribute('data-state', nextState);
      }

      // Update soft glass specular reflection coordinates on hovered panel
      const card = ev.target instanceof Element ? ev.target.closest('.glass-card, .metric-shelf') : null;
      if (this.hoveredCard && this.hoveredCard !== card) {
        this.hoveredCard.style.removeProperty('--mx');
        this.hoveredCard.style.removeProperty('--my');
      }
      this.hoveredCard = card;
      if (card) {
        const rect = card.getBoundingClientRect();
        if (rect.width > 0 && rect.height > 0) {
          const px = ((ev.clientX - rect.left) / rect.width) * 100;
          const py = ((ev.clientY - rect.top) / rect.height) * 100;
          card.style.setProperty('--mx', px.toFixed(1) + '%');
          card.style.setProperty('--my', py.toFixed(1) + '%');
        }
      }

      // Delicate micro-bubble trail only when moving briskly
      const now = performance.now();
      const speed = Math.hypot(this.tx - this.x, this.ty - this.y);
      if (speed > 14 && now - this.lastBubbleTs > 85 && this.state !== 'text') {
        this.lastBubbleTs = now;
        this.spawnBubble(this.x, this.y);
      }

      if (!this.rafId) {
        this.rafId = requestAnimationFrame(this.tick);
      }
    }

    onDown(ev) {
      if (!this.active || ev.pointerType === 'touch') return;
      this.spawnRipple(ev.clientX, ev.clientY);

      if (this.root) {
        this.root.classList.add('is-pressed');
        setTimeout(() => {
          if (this.root) this.root.classList.remove('is-pressed');
        }, 160);
      }

      // Subtle aquatic button ripple on interactive buttons
      const btn = ev.target instanceof Element ? ev.target.closest('.btn') : null;
      if (btn) {
        const rect = btn.getBoundingClientRect();
        const rx = ev.clientX - rect.left;
        const ry = ev.clientY - rect.top;
        const ring = document.createElement('span');
        ring.className = 'btn-water-ripple';
        ring.style.left = rx + 'px';
        ring.style.top = ry + 'px';
        btn.appendChild(ring);
        setTimeout(() => ring.remove(), 480);
      }
    }

    onLeave() {
      this.visible = false;
      if (this.root) this.root.classList.remove('is-visible');
    }

    onEnter() {
      this.visible = true;
      if (this.root) this.root.classList.add('is-visible');
    }

    spawnBubble(x, y) {
      if (!this.bubbles.length) return;
      const b = this.bubbles[this.bubbleIdx % this.bubbles.length];
      this.bubbleIdx++;
      const jitterX = (Math.random() - 0.5) * 6;
      const jitterY = (Math.random() - 0.5) * 6;
      b.style.left = (x + jitterX) + 'px';
      b.style.top = (y + jitterY) + 'px';
      b.classList.remove('pop');
      void b.offsetWidth;
      b.classList.add('pop');
    }

    spawnRipple(x, y) {
      if (!this.ripples.length) return;
      const r = this.ripples[this.rippleIdx % this.ripples.length];
      this.rippleIdx++;
      r.style.left = x + 'px';
      r.style.top = y + 'px';
      r.classList.remove('expand');
      void r.offsetWidth;
      r.classList.add('expand');
    }

    tick() {
      this.rafId = 0;
      if (!this.active || !this.drop || !this.halo || document.hidden) return;

      // Smooth fluid inertia (droplet leads, soft halo trails slightly behind)
      const dx = this.tx - this.x;
      const dy = this.ty - this.y;
      this.vx = dx * 0.34;
      this.vy = dy * 0.34;
      this.x += this.vx;
      this.y += this.vy;

      this.hx += (this.tx - this.hx) * 0.17;
      this.hy += (this.ty - this.hy) * 0.17;

      const speed = Math.hypot(this.vx, this.vy);
      const stretch = Math.min(1.24, 1 + speed * 0.012);
      const squash = 1 / Math.sqrt(stretch);
      const angle = speed > 0.6 ? Math.atan2(this.vy, this.vx) * (180 / Math.PI) : 0;

      this.drop.style.transform =
        `translate3d(${this.x.toFixed(1)}px, ${this.y.toFixed(1)}px, 0) translate(-50%, -50%) rotate(${angle.toFixed(1)}deg) scale(${stretch.toFixed(3)}, ${squash.toFixed(3)})`;
      this.halo.style.transform =
        `translate3d(${this.hx.toFixed(1)}px, ${this.hy.toFixed(1)}px, 0) translate(-50%, -50%)`;

      // Sleep rAF loop automatically once settled within 0.25px
      if (Math.hypot(this.tx - this.x, this.ty - this.y) > 0.25 || Math.hypot(this.tx - this.hx, this.ty - this.hy) > 0.25) {
        this.rafId = requestAnimationFrame(this.tick);
      }
    }
  }

  function boot() {
    if (!window.__aqCursorEngine) {
      window.__aqCursorEngine = new AquaticCursorEngine();
    }
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', boot);
  } else {
    boot();
  }
})();
