/* ============================================================================
   AquaSense V7 — High-DPI Interactive Freshwater Tropical Aquascape Engine
   6-layer depth composition • 6 anatomically detailed schooling tropical fish
   Interactive Aquascape Studio: direct drag/rotate/resize, depth layering,
   live drag-and-drop preview, substrate grounding, & dynamic fish avoidance
   60 FPS with DPR cap (1.5x), IntersectionObserver pause, & reduced-motion
   ============================================================================ */

(function () {
  'use strict';

  const INSTANCES = new WeakMap();

  const DEFAULT_OBJECTS = [
    { id: 'aq-val-left', object_type: 'vallisneria', category: 'plants', x: 0.13, y: 0.85, scale: 1.05, rotation: 0, layer: 'background', flip_x: false },
    { id: 'aq-rotala-left', object_type: 'java_fern', category: 'plants', x: 0.29, y: 0.82, scale: 0.92, rotation: -4, layer: 'background', flip_x: false },
    { id: 'aq-val-right', object_type: 'vallisneria', category: 'plants', x: 0.86, y: 0.86, scale: 1.0, rotation: 0, layer: 'background', flip_x: true },
    { id: 'aq-fern-right', object_type: 'java_fern', category: 'plants', x: 0.72, y: 0.82, scale: 0.95, rotation: 5, layer: 'background', flip_x: true },
    { id: 'aq-wood-main', object_type: 'spider_wood', category: 'driftwood', x: 0.30, y: 0.72, scale: 1.12, rotation: 0, layer: 'midground', flip_x: false },
    { id: 'aq-seiryu-left', object_type: 'rock_cluster', category: 'rocks', x: 0.22, y: 0.82, scale: 1.08, rotation: 0, layer: 'midground', flip_x: false },
    { id: 'aq-seiryu-right', object_type: 'seiryu_rock', category: 'rocks', x: 0.81, y: 0.82, scale: 0.96, rotation: 4, layer: 'midground', flip_x: false },
    { id: 'aq-anubias-left', object_type: 'anubias', category: 'plants', x: 0.25, y: 0.74, scale: 1.0, rotation: -6, layer: 'midground', flip_x: false },
    { id: 'aq-anubias-right', object_type: 'anubias', category: 'plants', x: 0.78, y: 0.77, scale: 0.88, rotation: 8, layer: 'midground', flip_x: true },
    { id: 'aq-grass-left', object_type: 'hairgrass', category: 'plants', x: 0.14, y: 0.89, scale: 1.0, rotation: 0, layer: 'foreground', flip_x: false },
    { id: 'aq-grass-mid', object_type: 'hairgrass', category: 'plants', x: 0.35, y: 0.89, scale: 0.9, rotation: 0, layer: 'foreground', flip_x: false },
    { id: 'aq-grass-right', object_type: 'hairgrass', category: 'plants', x: 0.73, y: 0.89, scale: 0.95, rotation: 0, layer: 'foreground', flip_x: true },
    { id: 'aq-pebbles-center', object_type: 'pebble_path', category: 'decorations', x: 0.52, y: 0.90, scale: 1.0, rotation: 0, layer: 'foreground', flip_x: false },
  ];

  function clamp(v, lo, hi) {
    return v < lo ? lo : v > hi ? hi : v;
  }

  function lerp(a, b, t) {
    return a + (b - a) * t;
  }

  function normalizeAngleDeg(deg) {
    let d = ((deg + 180) % 360 + 360) % 360 - 180;
    if (d === -180) d = 180;
    return d;
  }

  // Deterministic pseudo-random generator for stable ambient details
  function mulberry32(seed) {
    let a = seed >>> 0;
    return function () {
      a |= 0;
      a = (a + 0x6d2b79f5) | 0;
      let t = Math.imul(a ^ (a >>> 15), 1 | a);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }

  class AquascapeRenderer {
    constructor(canvas) {
      this.canvas = canvas;
      this.ctx = canvas.getContext('2d', { alpha: false });
      this.running = false;
      this.inView = true;
      this.rafId = 0;
      this.lastTs = 0;
      this.time = 12.4;
      this.width = 960;
      this.height = 540;
      this.dpr = 1;

      this.targetWaterLevel = 86.5;
      this.waterLevel = 86.5;
      this.feedingActive = false;
      this.hoverNx = -1;
      this.hoverAlpha = 0;

      // Aquascape Studio Interactive State
      this.editMode = false;
      this.objects = DEFAULT_OBJECTS.map((o) => ({ ...o }));
      this.lastObjectsJson = '';
      this.selectedId = null;
      this.hoveredId = null;
      this.interaction = null; // { mode: 'drag'|'rotate'|'resize', objId, ... }
      this.snapActive = false;
      this.dropPreview = null; // { object_type, nx, ny, valid }
      this.popAnimations = new Map(); // id -> startTimestampMs

      this.rand = mulberry32(202605);
      this.initSceneObjects();
      this.rebuildObstacles();
      this.bindObservers();
      this.resize();
      this.readDataset();
      this.start();
    }

    getCatalog() {
      return window.AquaScapeCatalog || null;
    }

    getObjectMeta(objType) {
      const cat = this.getCatalog();
      if (cat && cat.getMeta) return cat.getMeta(objType);
      return { category: 'rocks', label: objType, defaultLayer: 'midground', rx: 52, ry: 38, solid: true };
    }

    getObjectMetrics(obj) {
      const w = this.width;
      const h = this.height;
      const meta = this.getObjectMeta(obj.object_type);
      const baseScale = clamp(w / 960, 0.45, 1.3);
      const layerScale = obj.layer === 'background' ? 0.88 : obj.layer === 'foreground' ? 1.06 : 1.0;
      const finalScale = (obj.scale || 1) * baseScale * layerScale;
      const cx = obj.x * w;
      const cy = obj.y * h;
      const rx = Math.max(24, meta.rx * finalScale);
      const ry = Math.max(20, meta.ry * finalScale);
      const haloR = Math.max(28, Math.min(Math.max(rx, ry) * 1.06 + 10, Math.min(w, h) * 0.34));
      return { cx, cy, rx, ry, haloR, finalScale, meta };
    }

    getHandlePositions(obj) {
      const m = this.getObjectMetrics(obj);
      const pad = clamp(m.haloR, 34, 130);
      const rotHandle = {
        x: clamp(m.cx, 22, this.width - 22),
        y: clamp(m.cy - pad - 14, 22, this.height - 22),
      };
      const resizeHandle = {
        x: clamp(m.cx + pad + 12, 22, this.width - 22),
        y: clamp(m.cy, 22, this.height - 22),
      };
      return { rotHandle, resizeHandle, metrics: m };
    }

    readDataset() {
      const ds = this.canvas.dataset;
      const wl = parseFloat(ds.waterLevel);
      if (!Number.isNaN(wl)) {
        this.targetWaterLevel = clamp(wl, 20, 98);
      }
      this.feedingActive = ds.feeding === 'true';

      const nextEdit = ds.editMode === 'true';
      if (nextEdit !== this.editMode) {
        this.editMode = nextEdit;
        if (!this.editMode) {
          this.interaction = null;
          this.hoveredId = null;
          this.dropPreview = null;
          this.snapActive = false;
          this.canvas.style.cursor = '';
        }
      }

      const nextSel = ds.selectedId && ds.selectedId.length > 0 ? ds.selectedId : null;
      if (!this.interaction) {
        this.selectedId = nextSel;
      }

      const rawObjs = ds.objects;
      if (rawObjs && rawObjs !== this.lastObjectsJson && !this.interaction) {
        try {
          const parsed = JSON.parse(rawObjs);
          if (Array.isArray(parsed)) {
            const prevIds = new Set(this.objects.map((o) => o.id));
            const nowMs = performance.now();
            for (const o of parsed) {
              if (this.lastObjectsJson && !prevIds.has(o.id)) {
                this.popAnimations.set(o.id, nowMs);
              }
            }
            this.objects = parsed.map((o) => ({
              id: String(o.id || ''),
              object_type: String(o.object_type || 'medium_rock'),
              category: String(o.category || 'rocks'),
              x: clamp(Number(o.x) || 0.5, 0.04, 0.96),
              y: clamp(Number(o.y) || 0.8, 0.16, 0.94),
              scale: clamp(Number(o.scale) || 1.0, 0.45, 2.1),
              rotation: clamp(Number(o.rotation) || 0, -180, 180),
              layer: o.layer === 'background' || o.layer === 'foreground' ? o.layer : 'midground',
              flip_x: Boolean(o.flip_x),
            }));
            this.lastObjectsJson = rawObjs;
            this.rebuildObstacles();
          }
        } catch (_e) {
          // Ignore transient malformed JSON
        }
      }
    }

    rebuildObstacles() {
      const obs = [];
      for (const obj of this.objects) {
        const meta = this.getObjectMeta(obj.object_type);
        if (!meta.solid) continue;
        const factor = obj.layer === 'background' ? 0.55 : 0.92;
        const rx = clamp(((meta.rx * (obj.scale || 1)) / 960) * factor, 0.04, 0.20);
        const ry = clamp(((meta.ry * (obj.scale || 1)) / 540) * factor, 0.04, 0.22);
        obs.push({ nx: obj.x, ny: obj.y, rx, ry });
      }
      this.obstacles = obs;
    }

    isReducedMotion() {
      const rootReduced = document.documentElement.getAttribute('data-reduce-motion') === 'true';
      const mqReduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      return rootReduced || mqReduced;
    }

    initSceneObjects() {
      const r = this.rand;

      // 6 Harmonious Freshwater Tropical Fish:
      // 3 Cardinal/Neon Tetras (gentle schooling), 2 Harlequin Rasboras, 1 Pearl-Gold Veil Guppy
      this.fish = [
        {
          species: 'neon',
          x: 0.44, y: 0.42, z: 1.04,
          vx: 0.048, vy: -0.005,
          baseSpeed: 0.048,
          size: 27,
          phase: 0.2,
          turnFlip: 1,
          targetX: 0.72, targetY: 0.40,
          retargetIn: 3.2,
          schoolId: 1,
        },
        {
          species: 'neon',
          x: 0.38, y: 0.48, z: 0.94,
          vx: 0.044, vy: 0.004,
          baseSpeed: 0.045,
          size: 25,
          phase: 1.9,
          turnFlip: 1,
          targetX: 0.68, targetY: 0.47,
          retargetIn: 4.1,
          schoolId: 1,
        },
        {
          species: 'neon',
          x: 0.49, y: 0.36, z: 0.80,
          vx: 0.041, vy: 0.002,
          baseSpeed: 0.042,
          size: 23,
          phase: 3.4,
          turnFlip: 1,
          targetX: 0.74, targetY: 0.35,
          retargetIn: 2.7,
          schoolId: 1,
        },
        {
          species: 'rasbora',
          x: 0.66, y: 0.54, z: 1.08,
          vx: -0.036, vy: -0.004,
          baseSpeed: 0.036,
          size: 32,
          phase: 0.8,
          turnFlip: -1,
          targetX: 0.34, targetY: 0.36,
          retargetIn: 4.8,
          schoolId: 2,
        },
        {
          species: 'rasbora',
          x: 0.73, y: 0.47, z: 0.84,
          vx: -0.032, vy: 0.003,
          baseSpeed: 0.033,
          size: 28,
          phase: 2.6,
          turnFlip: -1,
          targetX: 0.42, targetY: 0.44,
          retargetIn: 5.5,
          schoolId: 2,
        },
        {
          species: 'guppy',
          x: 0.56, y: 0.30, z: 1.00,
          vx: 0.029, vy: 0.003,
          baseSpeed: 0.029,
          size: 30,
          phase: 4.5,
          turnFlip: 1,
          targetX: 0.76, targetY: 0.33,
          retargetIn: 4.2,
          schoolId: 0,
        },
      ];

      // Subtle suspended water micro-particles
      this.particles = [];
      for (let i = 0; i < 36; i++) {
        this.particles.push({
          nx: r(),
          ny: 0.12 + r() * 0.76,
          r: 0.7 + r() * 1.4,
          vx: 0.004 + r() * 0.007,
          vy: (r() - 0.5) * 0.003,
          alpha: 0.14 + r() * 0.24,
          phase: r() * Math.PI * 2,
        });
      }

      // Delicate rising oxygen bubbles
      this.bubbles = [];
      for (let i = 0; i < 14; i++) {
        const rightSide = i % 3 === 0;
        this.bubbles.push({
          originX: rightSide ? 0.84 + (r() - 0.5) * 0.05 : 0.14 + (r() - 0.5) * 0.05,
          nx: rightSide ? 0.84 : 0.14,
          ny: 0.16 + r() * 0.68,
          r: 1.2 + r() * 2.4,
          vy: 0.038 + r() * 0.035,
          wobble: r() * Math.PI * 2,
        });
      }

      this.pellets = [];
    }

    canvasPointFromEvent(ev) {
      const rect = this.canvas.getBoundingClientRect();
      const x = ev.clientX - rect.left;
      const y = ev.clientY - rect.top;
      return {
        x,
        y,
        nx: rect.width > 0 ? x / rect.width : 0.5,
        ny: rect.height > 0 ? y / rect.height : 0.5,
      };
    }

    hitTestObject(px, py) {
      const order = ['foreground', 'midground', 'background'];
      for (const layerName of order) {
        for (let i = this.objects.length - 1; i >= 0; i--) {
          const obj = this.objects[i];
          if (obj.layer !== layerName) continue;
          const m = this.getObjectMetrics(obj);
          const dx = px - m.cx;
          const dy = py - m.cy;
          const rad = -((obj.rotation || 0) * Math.PI) / 180;
          const cos = Math.cos(rad);
          const sin = Math.sin(rad);
          const lx = dx * cos - dy * sin;
          const ly = dx * sin + dy * cos;
          const hitRx = Math.max(26, m.rx * 0.98);
          const hitRy = Math.max(24, m.ry * 0.98);
          // Tall background plants grow upward from base anchor (y=0 down to -ry*1.4)
          const yCenterShift =
            obj.object_type === 'vallisneria'
              ? -hitRy * 0.68
              : obj.object_type === 'java_fern' || obj.object_type === 'fan_ornament'
              ? -hitRy * 0.4
              : 0;
          const ny = (ly - yCenterShift) / hitRy;
          const nx = lx / hitRx;
          if (nx * nx + ny * ny <= 1.18) {
            return obj;
          }
        }
      }
      return null;
    }

    substrateSnapY(nx) {
      // Matches sculpted aquasoil / sand curve so objects sit naturally grounded
      return 0.855 - Math.sin(nx * Math.PI) * 0.015;
    }

    emitEvent(name, detail) {
      this.canvas.dispatchEvent(
        new CustomEvent(name, {
          bubbles: true,
          detail: typeof detail === 'string' ? detail : JSON.stringify(detail),
        })
      );
    }

    bindObservers() {
      this.resizeObserver = new ResizeObserver(() => this.resize());
      this.resizeObserver.observe(this.canvas);

      this.mutationObserver = new MutationObserver(() => this.readDataset());
      this.mutationObserver.observe(this.canvas, {
        attributes: true,
        attributeFilter: ['data-water-level', 'data-feeding', 'data-edit-mode', 'data-selected-id', 'data-objects'],
      });

      this.intersectionObserver = new IntersectionObserver(
        (entries) => {
          this.inView = entries.some((e) => e.isIntersecting);
          if (this.inView && !document.hidden && !this.running) {
            this.start();
          }
        },
        { threshold: 0.05 }
      );
      this.intersectionObserver.observe(this.canvas);

      this.onVisChange = () => {
        if (!document.hidden && this.inView && !this.running) {
          this.start();
        }
      };
      document.addEventListener('visibilitychange', this.onVisChange);

      // Pointer Down (Aquascape Studio Direct Manipulation)
      this.onPointerDown = (ev) => {
        if (!this.editMode) return;
        if (ev.button !== undefined && ev.button !== 0) return;

        const pt = this.canvasPointFromEvent(ev);
        const selObj = this.selectedId ? this.objects.find((o) => o.id === this.selectedId) : null;

        // 1. Check on-canvas Transform Handles for currently selected object
        if (selObj) {
          const { rotHandle, resizeHandle } = this.getHandlePositions(selObj);
          const dRot = Math.hypot(pt.x - rotHandle.x, pt.y - rotHandle.y);
          if (dRot <= 22) {
            ev.preventDefault();
            try { this.canvas.setPointerCapture(ev.pointerId); } catch (_e) {}
            const cx = selObj.x * this.width;
            const cy = selObj.y * this.height;
            const startPointerAngle = Math.atan2(pt.y - cy, pt.x - cx);
            this.interaction = {
              mode: 'rotate',
              pointerId: ev.pointerId,
              objId: selObj.id,
              startPointerAngle,
              startRotation: selObj.rotation || 0,
              changed: false,
            };
            this.canvas.style.cursor = 'grabbing';
            return;
          }

          const dRes = Math.hypot(pt.x - resizeHandle.x, pt.y - resizeHandle.y);
          if (dRes <= 22) {
            ev.preventDefault();
            try { this.canvas.setPointerCapture(ev.pointerId); } catch (_e) {}
            const cx = selObj.x * this.width;
            const cy = selObj.y * this.height;
            const startDist = Math.max(20, Math.hypot(pt.x - cx, pt.y - cy));
            this.interaction = {
              mode: 'resize',
              pointerId: ev.pointerId,
              objId: selObj.id,
              startDist,
              startScale: selObj.scale || 1.0,
              changed: false,
            };
            this.canvas.style.cursor = 'nwse-resize';
            return;
          }
        }

        // 2. Hit-test aquarium decoration objects
        const hit = this.hitTestObject(pt.x, pt.y);
        if (hit) {
          ev.preventDefault();
          try { this.canvas.setPointerCapture(ev.pointerId); } catch (_e) {}
          this.selectedId = hit.id;
          this.emitEvent('aq-select', { id: hit.id });
          this.interaction = {
            mode: 'drag',
            pointerId: ev.pointerId,
            objId: hit.id,
            offsetNx: hit.x - pt.nx,
            offsetNy: hit.y - pt.ny,
            startX: hit.x,
            startY: hit.y,
            changed: false,
          };
          this.canvas.style.cursor = 'grabbing';
        } else {
          if (this.selectedId !== null) {
            this.selectedId = null;
            this.emitEvent('aq-select', { id: null });
          }
        }
      };

      // Pointer Move (Hover shimmer + Studio Drag/Rotate/Resize)
      this.onPointerMove = (ev) => {
        const pt = this.canvasPointFromEvent(ev);
        if (ev.pointerType !== 'touch') {
          this.hoverNx = clamp(pt.nx, 0, 1);
        }

        if (!this.editMode) return;

        if (this.interaction) {
          ev.preventDefault();
          const obj = this.objects.find((o) => o.id === this.interaction.objId);
          if (!obj) return;

          if (this.interaction.mode === 'drag') {
            const surfMinY = this.surfaceYNorm() + 0.065;
            const nx = clamp(pt.nx + this.interaction.offsetNx, 0.05, 0.95);
            let ny = clamp(pt.ny + this.interaction.offsetNy, surfMinY, 0.93);

            // Gentle optional substrate snap for grounded natural placement
            const snapY = this.substrateSnapY(nx);
            if (Math.abs(ny - snapY) < 0.022) {
              ny = lerp(ny, snapY, 0.65);
              this.snapActive = true;
            } else {
              this.snapActive = false;
            }

            if (Math.hypot(nx - this.interaction.startX, ny - this.interaction.startY) > 0.002) {
              this.interaction.changed = true;
            }
            obj.x = Math.round(nx * 1000) / 1000;
            obj.y = Math.round(ny * 1000) / 1000;
            this.rebuildObstacles();
          } else if (this.interaction.mode === 'rotate') {
            const cx = obj.x * this.width;
            const cy = obj.y * this.height;
            const curAngle = Math.atan2(pt.y - cy, pt.x - cx);
            const deltaDeg = ((curAngle - this.interaction.startPointerAngle) * 180) / Math.PI;
            let nextRot = normalizeAngleDeg(this.interaction.startRotation + deltaDeg);
            if (Math.abs(nextRot) < 3.5) nextRot = 0; // gentle magnetic level snap
            nextRot = Math.round(nextRot * 10) / 10;
            if (Math.abs(nextRot - this.interaction.startRotation) > 0.3) {
              this.interaction.changed = true;
            }
            obj.rotation = clamp(nextRot, -180, 180);
          } else if (this.interaction.mode === 'resize') {
            const cx = obj.x * this.width;
            const cy = obj.y * this.height;
            const dist = Math.max(16, Math.hypot(pt.x - cx, pt.y - cy));
            const ratio = dist / this.interaction.startDist;
            const nextScale = Math.round(clamp(this.interaction.startScale * ratio, 0.45, 2.0) * 100) / 100;
            if (Math.abs(nextScale - this.interaction.startScale) > 0.01) {
              this.interaction.changed = true;
            }
            obj.scale = nextScale;
            this.rebuildObstacles();
          }
          return;
        }

        // Hover hit-testing & cursor updates when idle in edit mode
        if (ev.pointerType !== 'touch') {
          const selObj = this.selectedId ? this.objects.find((o) => o.id === this.selectedId) : null;
          if (selObj) {
            const { rotHandle, resizeHandle } = this.getHandlePositions(selObj);
            if (Math.hypot(pt.x - rotHandle.x, pt.y - rotHandle.y) <= 18) {
              this.canvas.style.cursor = 'grab';
              this.hoveredId = selObj.id;
              return;
            }
            if (Math.hypot(pt.x - resizeHandle.x, pt.y - resizeHandle.y) <= 18) {
              this.canvas.style.cursor = 'nwse-resize';
              this.hoveredId = selObj.id;
              return;
            }
          }
          const hit = this.hitTestObject(pt.x, pt.y);
          this.hoveredId = hit ? hit.id : null;
          this.canvas.style.cursor = hit ? 'grab' : 'default';
        }
      };

      const finishInteraction = (ev) => {
        if (!this.interaction) return;
        const done = this.interaction;
        this.interaction = null;
        this.snapActive = false;
        try {
          if (ev && ev.pointerId !== undefined) {
            this.canvas.releasePointerCapture(ev.pointerId);
          }
        } catch (_e) {}
        this.canvas.style.cursor = this.editMode ? 'default' : '';

        if (done.changed) {
          this.lastObjectsJson = JSON.stringify(this.objects);
          this.emitEvent('aq-commit', { objects: this.objects, selectedId: this.selectedId });
        }
      };

      this.onPointerUp = finishInteraction;
      this.onPointerCancel = finishInteraction;

      this.onPointerLeave = () => {
        this.hoverNx = -1;
        if (!this.interaction) {
          this.hoveredId = null;
        }
      };

      // HTML5 Drag & Drop from Object Library into Aquarium Canvas
      this.onDragOver = (ev) => {
        if (!this.editMode) return;
        ev.preventDefault();
        const pt = this.canvasPointFromEvent(ev);
        const objType = window.__aqDragType || 'medium_rock';
        const valid = pt.ny >= this.surfaceYNorm() + 0.04 && pt.ny <= 0.95 && pt.nx >= 0.03 && pt.nx <= 0.97;
        if (ev.dataTransfer) {
          ev.dataTransfer.dropEffect = valid ? 'copy' : 'none';
        }
        this.dropPreview = {
          object_type: objType,
          nx: clamp(pt.nx, 0.05, 0.95),
          ny: clamp(pt.ny, 0.06, 0.93),
          valid,
        };
      };

      this.onDragLeave = () => {
        this.dropPreview = null;
      };

      this.onDrop = (ev) => {
        if (!this.editMode) return;
        ev.preventDefault();
        const pt = this.canvasPointFromEvent(ev);
        const dtType = ev.dataTransfer ? ev.dataTransfer.getData('text/plain') : '';
        const objType = (dtType || window.__aqDragType || '').trim();
        this.dropPreview = null;
        window.__aqDragType = null;
        if (!objType) return;

        const surfMinY = this.surfaceYNorm() + 0.045;
        if (pt.ny < surfMinY) {
          this.emitEvent('aq-invalid-drop', { reason: 'above_water' });
          return;
        }
        const nx = Math.round(clamp(pt.nx, 0.06, 0.94) * 1000) / 1000;
        let ny = clamp(pt.ny, surfMinY + 0.02, 0.92);
        const snapY = this.substrateSnapY(nx);
        if (Math.abs(ny - snapY) < 0.04) ny = snapY;
        ny = Math.round(ny * 1000) / 1000;

        this.emitEvent('aq-drop-new', { object_type: objType, x: nx, y: ny });
      };

      this.canvas.addEventListener('pointerdown', this.onPointerDown);
      this.canvas.addEventListener('pointermove', this.onPointerMove);
      this.canvas.addEventListener('pointerup', this.onPointerUp);
      this.canvas.addEventListener('pointercancel', this.onPointerCancel);
      this.canvas.addEventListener('pointerleave', this.onPointerLeave, { passive: true });
      this.canvas.addEventListener('dragover', this.onDragOver);
      this.canvas.addEventListener('dragleave', this.onDragLeave);
      this.canvas.addEventListener('drop', this.onDrop);
    }

    destroy() {
      this.running = false;
      cancelAnimationFrame(this.rafId);
      if (this.resizeObserver) this.resizeObserver.disconnect();
      if (this.mutationObserver) this.mutationObserver.disconnect();
      if (this.intersectionObserver) this.intersectionObserver.disconnect();
      document.removeEventListener('visibilitychange', this.onVisChange);
      this.canvas.removeEventListener('pointerdown', this.onPointerDown);
      this.canvas.removeEventListener('pointermove', this.onPointerMove);
      this.canvas.removeEventListener('pointerup', this.onPointerUp);
      this.canvas.removeEventListener('pointercancel', this.onPointerCancel);
      this.canvas.removeEventListener('pointerleave', this.onPointerLeave);
      this.canvas.removeEventListener('dragover', this.onDragOver);
      this.canvas.removeEventListener('dragleave', this.onDragLeave);
      this.canvas.removeEventListener('drop', this.onDrop);
    }

    resize() {
      const rect = this.canvas.getBoundingClientRect();
      if (rect.width < 10 || rect.height < 10) return;
      this.dpr = Math.min(window.devicePixelRatio || 1, 1.25);
      this.width = Math.round(rect.width);
      this.height = Math.round(rect.height);
      this.canvas.width = Math.round(this.width * this.dpr);
      this.canvas.height = Math.round(this.height * this.dpr);
      this.render();
    }

    start() {
      if (this.running) return;
      this.running = true;
      this.lastTs = performance.now();
      const loop = (ts) => {
        if (!this.running) return;
        if (!document.body.contains(this.canvas)) {
          this.destroy();
          return;
        }
        if (document.hidden || !this.inView) {
          this.running = false;
          return;
        }
        // Render ~30fps (skip satu frame): ikan/ombak bergerak lambat,
        // menghemat setengah beban canvas tanpa terlihat patah.
        this._frameSkip = ((this._frameSkip || 0) + 1) % 2;
        if (this._frameSkip === 1) {
          this.rafId = requestAnimationFrame(loop);
          return;
        }
        const dt = Math.min((ts - this.lastTs) / 1000, 0.05);
        this.lastTs = ts;

        if (!this.isReducedMotion()) {
          this.update(dt);
        } else {
          this.waterLevel = lerp(this.waterLevel, this.targetWaterLevel, 0.15);
        }
        this.render();
        this.rafId = requestAnimationFrame(loop);
      };
      this.rafId = requestAnimationFrame(loop);
    }

    surfaceYNorm() {
      return 0.075 + ((100 - this.waterLevel) / 100) * 0.62;
    }

    pointInsideObstacle(nx, ny) {
      for (const ob of this.obstacles) {
        const dx = (nx - ob.nx) / (ob.rx * 1.12);
        const dy = (ny - ob.ny) / (ob.ry * 1.12);
        if (dx * dx + dy * dy < 1.0) return true;
      }
      return false;
    }

    update(dt) {
      this.time += dt;
      this.waterLevel = lerp(this.waterLevel, this.targetWaterLevel, clamp(dt * 2.2, 0, 1));
      this.hoverAlpha = lerp(this.hoverAlpha, this.hoverNx >= 0 ? 1 : 0, clamp(dt * 4, 0, 1));
      const surfY = this.surfaceYNorm();
      const minY = surfY + 0.085;
      const maxY = 0.77;

      // Update fish with organic steering, gentle schooling, and live obstacle avoidance
      for (let i = 0; i < this.fish.length; i++) {
        const f = this.fish[i];
        f.retargetIn -= dt;

        if (f.retargetIn <= 0 || Math.hypot(f.targetX - f.x, f.targetY - f.y) < 0.06) {
          f.retargetIn = 3.2 + Math.random() * 4.2;
          let tx = 0.5;
          let ty = minY + 0.16;
          for (let tries = 0; tries < 6; tries++) {
            const cx = 0.13 + Math.random() * 0.74;
            const cy = minY + Math.random() * Math.max(0.14, maxY - minY - 0.06);
            if (!this.pointInsideObstacle(cx, cy)) {
              tx = cx;
              ty = cy;
              break;
            }
          }
          f.targetX = tx;
          f.targetY = clamp(ty, minY, maxY);
        }

        let ax = (f.targetX - f.x) * 0.24;
        let ay = (f.targetY - f.y) * 0.28;

        if (f.schoolId === 1) {
          let cx = 0, cy = 0, cvx = 0, cvy = 0, n = 0;
          for (let j = 0; j < this.fish.length; j++) {
            if (i === j) continue;
            const o = this.fish[j];
            const dx = o.x - f.x;
            const dy = o.y - f.y;
            const d = Math.hypot(dx, dy);
            if (d < 0.075 && d > 0.001) {
              ax -= (dx / d) * 0.085;
              ay -= (dy / d) * 0.085;
            }
            if (o.schoolId === 1 && d < 0.32) {
              cx += o.x;
              cy += o.y;
              cvx += o.vx;
              cvy += o.vy;
              n++;
            }
          }
          if (n > 0) {
            ax += ((cx / n) - f.x) * 0.14 + ((cvx / n) - f.vx) * 0.45;
            ay += ((cy / n) - f.y) * 0.14 + ((cvy / n) - f.vy) * 0.45;
          }
        } else {
          for (let j = 0; j < this.fish.length; j++) {
            if (i === j) continue;
            const o = this.fish[j];
            const dx = f.x - o.x;
            const dy = f.y - o.y;
            const d = Math.hypot(dx, dy);
            if (d < 0.09 && d > 0.001) {
              ax += (dx / d) * 0.06;
              ay += (dy / d) * 0.06;
            }
          }
        }

        // Dynamic smooth repulsion around user-placed solid decorations
        for (const ob of this.obstacles) {
          const dx = (f.x - ob.nx) / ob.rx;
          const dy = (f.y - ob.ny) / ob.ry;
          const d = Math.hypot(dx, dy);
          if (d < 1.28 && d > 0.01) {
            const push = (1.28 - d) * 0.28;
            ax += (dx / d) * push;
            ay += (dy / d) * push;
          }
        }

        // Soft tank boundary repulsion
        if (f.x < 0.10) ax += (0.10 - f.x) * 1.4;
        if (f.x > 0.90) ax -= (f.x - 0.90) * 1.4;
        if (f.y < minY) ay += (minY - f.y) * 1.8;
        if (f.y > maxY) ay -= (f.y - maxY) * 1.6;

        ay += Math.sin(this.time * 1.1 + f.phase) * 0.006;

        f.vx += ax * dt;
        f.vy += ay * dt;

        const sp = Math.hypot(f.vx, f.vy) || 0.001;
        const desiredSp = f.baseSpeed * (0.86 + 0.24 * Math.sin(this.time * 0.65 + f.phase));
        const nextSp = lerp(sp, desiredSp, clamp(dt * 2.5, 0, 1));
        f.vx = (f.vx / sp) * nextSp;
        f.vy = clamp((f.vy / sp) * nextSp, -f.baseSpeed * 0.42, f.baseSpeed * 0.42);

        f.x = clamp(f.x + f.vx * dt, 0.07, 0.93);
        f.y = clamp(f.y + f.vy * dt, surfY + 0.06, 0.81);

        const dirSign = f.vx >= 0 ? 1 : -1;
        f.turnFlip = lerp(f.turnFlip, dirSign, clamp(dt * 5.2, 0, 1));
        f.phase += dt * (5.8 + (nextSp / f.baseSpeed) * 4.4);
      }

      for (const p of this.particles) {
        p.nx += p.vx * dt;
        p.ny += (p.vy + Math.sin(this.time * 0.7 + p.phase) * 0.0025) * dt;
        if (p.nx > 1.02) p.nx = -0.02;
        if (p.ny < surfY + 0.03) p.ny = 0.84;
        if (p.ny > 0.88) p.ny = surfY + 0.05;
      }

      for (const b of this.bubbles) {
        b.ny -= b.vy * dt;
        b.nx = b.originX + Math.sin(this.time * 2.1 + b.wobble) * 0.011;
        if (b.ny < surfY + 0.015) {
          b.ny = 0.80 + Math.random() * 0.08;
        }
      }

      if (this.feedingActive && this.pellets.length < 18 && Math.random() < dt * 7) {
        this.pellets.push({
          nx: 0.36 + Math.random() * 0.28,
          ny: surfY + 0.01,
          vy: 0.055 + Math.random() * 0.035,
          vx: (Math.random() - 0.5) * 0.015,
          r: 1.4 + Math.random() * 1.1,
          life: 1,
        });
      }
      for (let i = this.pellets.length - 1; i >= 0; i--) {
        const g = this.pellets[i];
        g.ny += g.vy * dt;
        g.nx += g.vx * dt;
        g.life -= dt * 0.18;
        if (g.ny > 0.86 || g.life <= 0) this.pellets.splice(i, 1);
      }
    }

    drawObjectsLayer(ctx, layerName, w, h, nowMs) {
      const cat = this.getCatalog();
      if (!cat || !cat.drawObject) return;
      for (const obj of this.objects) {
        if (obj.layer !== layerName) continue;
        let popScale = 1;
        const startPop = this.popAnimations.get(obj.id);
        if (startPop !== undefined) {
          const t = (nowMs - startPop) / 260;
          if (t >= 1) {
            this.popAnimations.delete(obj.id);
          } else {
            // Smooth spring settle 0.82 -> 1.04 -> 1.0
            popScale = t < 0.65 ? lerp(0.82, 1.04, t / 0.65) : lerp(1.04, 1.0, (t - 0.65) / 0.35);
          }
        }
        cat.drawObject(ctx, obj, w, h, this.time, { popScale });
      }
    }

    drawStudioOverlays(ctx, w, h, surfY) {
      if (!this.editMode) return;

      // 1. Subtle substrate grounding guide line while dragging near floor
      if (this.snapActive) {
        ctx.save();
        ctx.strokeStyle = 'rgba(230, 246, 242, 0.28)';
        ctx.lineWidth = 1;
        ctx.setLineDash([5, 6]);
        ctx.beginPath();
        ctx.moveTo(w * 0.05, h * 0.855);
        ctx.quadraticCurveTo(w * 0.5, h * 0.84, w * 0.95, h * 0.855);
        ctx.stroke();
        ctx.restore();
      }

      // 2. Subtle optical hover ring (non-selected hovered item)
      if (this.hoveredId && this.hoveredId !== this.selectedId && !this.interaction) {
        const hObj = this.objects.find((o) => o.id === this.hoveredId);
        if (hObj) {
          const m = this.getObjectMetrics(hObj);
          ctx.save();
          ctx.strokeStyle = 'rgba(255, 255, 255, 0.28)';
          ctx.lineWidth = 1.25;
          ctx.beginPath();
          ctx.ellipse(m.cx, m.cy, Math.max(24, m.rx * 0.92), Math.max(20, m.ry * 0.86), ((hObj.rotation || 0) * Math.PI) / 180, 0, Math.PI * 2);
          ctx.stroke();
          ctx.restore();
        }
      }

      // 3. Selected object optical halo + translucent Liquid Glass Rotate & Resize handles
      if (this.selectedId) {
        const selObj = this.objects.find((o) => o.id === this.selectedId);
        if (selObj) {
          const { rotHandle, resizeHandle, metrics: m } = this.getHandlePositions(selObj);
          ctx.save();

          // Soft ambient optical glow behind halo
          const haloGrad = ctx.createRadialGradient(m.cx, m.cy, m.haloR * 0.65, m.cx, m.cy, m.haloR + 12);
          haloGrad.addColorStop(0, 'rgba(255, 255, 255, 0)');
          haloGrad.addColorStop(0.7, 'rgba(232, 248, 246, 0.14)');
          haloGrad.addColorStop(1, 'rgba(232, 248, 246, 0)');
          ctx.fillStyle = haloGrad;
          ctx.beginPath();
          ctx.arc(m.cx, m.cy, m.haloR + 12, 0, Math.PI * 2);
          ctx.fill();

          // Delicate translucent circular halo ring (no heavy rectangle!)
          ctx.strokeStyle = 'rgba(255, 255, 255, 0.62)';
          ctx.lineWidth = 1.4;
          ctx.beginPath();
          ctx.arc(m.cx, m.cy, m.haloR, 0, Math.PI * 2);
          ctx.stroke();

          // Connector stems to glass handles
          ctx.strokeStyle = 'rgba(255, 255, 255, 0.38)';
          ctx.lineWidth = 1.1;
          ctx.beginPath();
          ctx.moveTo(m.cx, m.cy - m.haloR);
          ctx.lineTo(rotHandle.x, rotHandle.y + 11);
          ctx.moveTo(m.cx + m.haloR, m.cy);
          ctx.lineTo(resizeHandle.x - 11, resizeHandle.y);
          ctx.stroke();

          // Rotate Handle (Top Liquid Glass Bead)
          this.drawGlassHandle(ctx, rotHandle.x, rotHandle.y, 'rotate', this.interaction && this.interaction.mode === 'rotate');

          // Resize Handle (Right Liquid Glass Bead)
          this.drawGlassHandle(ctx, resizeHandle.x, resizeHandle.y, 'resize', this.interaction && this.interaction.mode === 'resize');

          ctx.restore();
        }
      }

      // 4. Live Drag-and-Drop Placement Preview from Object Library
      if (this.dropPreview) {
        const dp = this.dropPreview;
        const cat = this.getCatalog();
        const px = dp.nx * w;
        const py = dp.ny * h;
        const meta = this.getObjectMeta(dp.object_type);

        ctx.save();
        if (cat && cat.drawObject) {
          cat.drawObject(
            ctx,
            {
              id: '__preview__',
              object_type: dp.object_type,
              category: meta.category,
              x: dp.nx,
              y: dp.ny,
              scale: 1.0,
              rotation: 0,
              layer: meta.defaultLayer || 'midground',
              flip_x: false,
            },
            w,
            h,
            this.time,
            { alpha: dp.valid ? 0.72 : 0.35 }
          );
        }

        // Translucent placement ring (soft white if valid, soft amber-coral if above water surface)
        const rRing = clamp(Math.max(meta.rx, meta.ry) * clamp(w / 960, 0.5, 1.2) * 0.85, 28, 80);
        ctx.strokeStyle = dp.valid ? 'rgba(255, 255, 255, 0.78)' : 'rgba(248, 120, 108, 0.88)';
        ctx.fillStyle = dp.valid ? 'rgba(255, 255, 255, 0.08)' : 'rgba(248, 120, 108, 0.14)';
        ctx.lineWidth = 1.6;
        ctx.beginPath();
        ctx.arc(px, py, rRing, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();

        if (!dp.valid && py < surfY + 26) {
          ctx.fillStyle = 'rgba(255, 232, 228, 0.92)';
          ctx.font = '500 12px "Geist", system-ui, sans-serif';
          ctx.textAlign = 'center';
          ctx.fillText('Letakkan di dalam air', px, Math.max(20, py - rRing - 8));
        }
        ctx.restore();
      }
    }

    drawGlassHandle(ctx, x, y, kind, active) {
      const r = active ? 13 : 11.5;
      ctx.save();
      // Soft drop shadow
      ctx.fillStyle = 'rgba(0, 0, 0, 0.28)';
      ctx.beginPath();
      ctx.arc(x, y + 2, r + 1, 0, Math.PI * 2);
      ctx.fill();

      // Frosted neutral glass fill
      const g = ctx.createRadialGradient(x - 3, y - 4, 1, x, y, r);
      g.addColorStop(0, active ? 'rgba(255, 255, 255, 0.56)' : 'rgba(255, 255, 255, 0.38)');
      g.addColorStop(1, active ? 'rgba(220, 235, 236, 0.28)' : 'rgba(200, 215, 218, 0.18)');
      ctx.fillStyle = g;
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.78)';
      ctx.lineWidth = 1.25;
      ctx.beginPath();
      ctx.arc(x, y, r, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();

      // Crisp minimalist icon inside handle
      ctx.strokeStyle = 'rgba(255, 255, 255, 0.95)';
      ctx.lineWidth = 1.5;
      ctx.lineCap = 'round';
      ctx.lineJoin = 'round';
      if (kind === 'rotate') {
        ctx.beginPath();
        ctx.arc(x, y, 4.5, -Math.PI * 0.75, Math.PI * 0.65);
        ctx.stroke();
        ctx.beginPath();
        ctx.moveTo(x + 2.8, y - 4.4);
        ctx.lineTo(x + 5.2, y - 3.6);
        ctx.lineTo(x + 4.0, y - 1.2);
        ctx.stroke();
      } else {
        // Diagonal resize arrows
        ctx.beginPath();
        ctx.moveTo(x - 3.8, y + 3.8);
        ctx.lineTo(x + 3.8, y - 3.8);
        ctx.moveTo(x + 0.8, y - 3.8);
        ctx.lineTo(x + 3.8, y - 3.8);
        ctx.lineTo(x + 3.8, y - 0.8);
        ctx.moveTo(x - 0.8, y + 3.8);
        ctx.lineTo(x - 3.8, y + 3.8);
        ctx.lineTo(x - 3.8, y + 0.8);
        ctx.stroke();
      }
      ctx.restore();
    }

    render() {
      const ctx = this.ctx;
      const w = this.width;
      const h = this.height;
      if (w < 10 || h < 10) return;

      const nowMs = performance.now();
      ctx.save();
      ctx.scale(this.dpr, this.dpr);

      const surfY = h * this.surfaceYNorm();

      // === LAYER 1: Overhead Rim Mist + Clear Freshwater Water Column ===
      const rimGrad = ctx.createLinearGradient(0, 0, 0, surfY + 12);
      rimGrad.addColorStop(0, '#182226');
      rimGrad.addColorStop(0.6, '#1E2C30');
      rimGrad.addColorStop(1, '#263C41');
      ctx.fillStyle = rimGrad;
      ctx.fillRect(0, 0, w, h);

      const topGlow = ctx.createRadialGradient(w * 0.45, 0, 8, w * 0.45, surfY * 0.4, w * 0.48);
      topGlow.addColorStop(0, 'rgba(230, 246, 242, 0.20)');
      topGlow.addColorStop(1, 'rgba(24, 34, 38, 0)');
      ctx.fillStyle = topGlow;
      ctx.fillRect(0, 0, w, surfY + 14);

      // Clip inside water body below wavy meniscus
      ctx.save();
      this.traceWaterSurfacePath(ctx, w, h, surfY);
      ctx.clip();

      const waterGrad = ctx.createLinearGradient(0, surfY, 0, h);
      waterGrad.addColorStop(0.00, '#2C5C62');
      waterGrad.addColorStop(0.18, '#1E464D');
      waterGrad.addColorStop(0.55, '#133037');
      waterGrad.addColorStop(0.85, '#0D2126');
      waterGrad.addColorStop(1.00, '#091518');
      ctx.fillStyle = waterGrad;
      ctx.fillRect(0, surfY - 20, w, h - surfY + 30);

      const sunGlow = ctx.createRadialGradient(w * 0.42, surfY, 10, w * 0.42, surfY + h * 0.22, w * 0.56);
      sunGlow.addColorStop(0, 'rgba(218, 245, 240, 0.30)');
      sunGlow.addColorStop(0.45, 'rgba(130, 198, 196, 0.10)');
      sunGlow.addColorStop(1, 'rgba(13, 33, 38, 0)');
      ctx.fillStyle = sunGlow;
      ctx.fillRect(0, surfY - 10, w, h);

      this.drawLightRays(ctx, w, h, surfY);

      // === LAYER 2: Distant Silhouettes & Background Editable Objects ===
      this.drawDistantStones(ctx, w, h);
      this.drawObjectsLayer(ctx, 'background', w, h, nowMs);

      // Far swimming fish (z < 0.88 swim naturally behind midground hardscape)
      const farFish = this.fish.filter((f) => f.z < 0.88).sort((a, b) => a.z - b.z);
      for (const f of farFish) {
        this.drawFish(ctx, f, w, h);
      }

      // === LAYER 3: Substrate, Midground Editable Hardscape & Floor Caustics ===
      this.drawSubstrate(ctx, w, h);
      this.drawObjectsLayer(ctx, 'midground', w, h, nowMs);
      this.drawFloorCaustics(ctx, w, h);

      // === LAYER 4: Main & Foreground Swimming Fish ===
      const nearFish = this.fish.filter((f) => f.z >= 0.88).sort((a, b) => a.z - b.z);
      for (const f of nearFish) {
        this.drawFish(ctx, f, w, h);
      }

      // === LAYER 5: Foreground Editable Decorations & Flora ===
      this.drawObjectsLayer(ctx, 'foreground', w, h, nowMs);

      // === LAYER 6: Micro-Particles, Oxygen Bubbles & Sinking Food ===
      this.drawParticlesAndBubbles(ctx, w, h, surfY);

      // Subtle optical glass edge vignette
      const vig = ctx.createRadialGradient(w * 0.5, h * 0.48, w * 0.32, w * 0.5, h * 0.5, w * 0.72);
      vig.addColorStop(0, 'rgba(0,0,0,0)');
      vig.addColorStop(1, 'rgba(4, 10, 12, 0.34)');
      ctx.fillStyle = vig;
      ctx.fillRect(0, 0, w, h);

      ctx.restore();

      // Luminous water surface meniscus reflection line
      this.drawWaterMeniscus(ctx, w, surfY);

      // Interactive Aquascape Studio Selection Halo, Handles & Drop Preview (unclipped above water)
      this.drawStudioOverlays(ctx, w, h, surfY);

      ctx.restore();
    }

    traceWaterSurfacePath(ctx, w, h, surfY) {
      ctx.beginPath();
      ctx.moveTo(0, surfY);
      const segs = 28;
      for (let i = 0; i <= segs; i++) {
        const x = (i / segs) * w;
        const wave =
          Math.sin(i * 0.45 + this.time * 1.25) * 3.2 +
          Math.cos(i * 0.85 - this.time * 0.9) * 1.6;
        ctx.lineTo(x, surfY + wave);
      }
      ctx.lineTo(w, h + 10);
      ctx.lineTo(0, h + 10);
      ctx.closePath();
    }

    drawWaterMeniscus(ctx, w, surfY) {
      ctx.save();
      ctx.beginPath();
      const segs = 32;
      for (let i = 0; i <= segs; i++) {
        const x = (i / segs) * w;
        const wave =
          Math.sin(i * 0.45 + this.time * 1.25) * 3.2 +
          Math.cos(i * 0.85 - this.time * 0.9) * 1.6;
        if (i === 0) ctx.moveTo(x, surfY + wave);
        else ctx.lineTo(x, surfY + wave);
      }
      const lineGrad = ctx.createLinearGradient(0, 0, w, 0);
      lineGrad.addColorStop(0, 'rgba(215, 240, 238, 0.16)');
      lineGrad.addColorStop(0.38, 'rgba(235, 252, 250, 0.62)');
      lineGrad.addColorStop(0.68, 'rgba(220, 246, 244, 0.46)');
      lineGrad.addColorStop(1, 'rgba(200, 232, 230, 0.15)');
      ctx.strokeStyle = lineGrad;
      ctx.lineWidth = 2;
      ctx.stroke();

      ctx.lineWidth = 8;
      ctx.strokeStyle = 'rgba(215, 246, 242, 0.09)';
      ctx.stroke();

      if (this.hoverAlpha > 0.02 && this.hoverNx >= 0) {
        const hx = this.hoverNx * w;
        const g = ctx.createRadialGradient(hx, surfY, 2, hx, surfY + 6, w * 0.14);
        g.addColorStop(0, `rgba(240, 252, 250, ${0.26 * this.hoverAlpha})`);
        g.addColorStop(1, 'rgba(240, 252, 250, 0)');
        ctx.fillStyle = g;
        ctx.fillRect(hx - w * 0.16, surfY - 12, w * 0.32, 36);
      }
      ctx.restore();
    }

    drawLightRays(ctx, w, h, surfY) {
      ctx.save();
      const rays = [
        { x: 0.22, topW: 0.08, botShift: 0.09, botW: 0.19, alpha: 0.09 },
        { x: 0.44, topW: 0.11, botShift: 0.07, botW: 0.24, alpha: 0.11 },
        { x: 0.67, topW: 0.07, botShift: 0.08, botW: 0.17, alpha: 0.075 },
      ];
      for (let i = 0; i < rays.length; i++) {
        const r = rays[i];
        const drift = Math.sin(this.time * 0.42 + i * 2.1) * 0.018;
        const pulse = 0.82 + 0.18 * Math.sin(this.time * 0.68 + i * 1.6);
        const x1 = (r.x + drift) * w;
        const x2 = (r.x + r.topW + drift) * w;
        const bx1 = (r.x + r.botShift - 0.03 + drift * 1.4) * w;
        const bx2 = (r.x + r.botShift + r.botW + drift * 1.4) * w;

        const g = ctx.createLinearGradient(x1, surfY, bx1, h * 0.92);
        g.addColorStop(0, `rgba(226, 250, 245, ${r.alpha * pulse})`);
        g.addColorStop(0.62, `rgba(170, 224, 218, ${r.alpha * 0.32 * pulse})`);
        g.addColorStop(1, 'rgba(170, 224, 218, 0)');
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.moveTo(x1, surfY);
        ctx.lineTo(x2, surfY);
        ctx.lineTo(bx2, h * 0.94);
        ctx.lineTo(bx1, h * 0.94);
        ctx.closePath();
        ctx.fill();
      }
      ctx.restore();
    }

    drawDistantStones(ctx, w, h) {
      ctx.save();
      ctx.fillStyle = 'rgba(14, 30, 33, 0.66)';
      ctx.beginPath();
      ctx.moveTo(w * 0.02, h * 0.88);
      ctx.quadraticCurveTo(w * 0.12, h * 0.66, w * 0.25, h * 0.77);
      ctx.quadraticCurveTo(w * 0.34, h * 0.82, w * 0.40, h * 0.88);
      ctx.closePath();
      ctx.fill();

      ctx.beginPath();
      ctx.moveTo(w * 0.68, h * 0.88);
      ctx.quadraticCurveTo(w * 0.82, h * 0.68, w * 0.96, h * 0.79);
      ctx.lineTo(w * 1.0, h * 0.88);
      ctx.closePath();
      ctx.fill();
      ctx.restore();
    }

    drawSubstrate(ctx, w, h) {
      ctx.save();
      const soilGrad = ctx.createLinearGradient(0, h * 0.78, 0, h);
      soilGrad.addColorStop(0, '#232824');
      soilGrad.addColorStop(1, '#121513');
      ctx.fillStyle = soilGrad;
      ctx.beginPath();
      ctx.moveTo(0, h * 0.83);
      ctx.quadraticCurveTo(w * 0.22, h * 0.78, w * 0.42, h * 0.85);
      ctx.quadraticCurveTo(w * 0.65, h * 0.88, w * 0.84, h * 0.81);
      ctx.quadraticCurveTo(w * 0.94, h * 0.79, w, h * 0.82);
      ctx.lineTo(w, h);
      ctx.lineTo(0, h);
      ctx.closePath();
      ctx.fill();

      const sandGrad = ctx.createLinearGradient(0, h * 0.84, 0, h);
      sandGrad.addColorStop(0, '#8A816E');
      sandGrad.addColorStop(0.38, '#6B6556');
      sandGrad.addColorStop(1, '#3D3B34');
      ctx.fillStyle = sandGrad;
      ctx.beginPath();
      ctx.moveTo(0, h * 0.90);
      ctx.quadraticCurveTo(w * 0.28, h * 0.86, w * 0.50, h * 0.84);
      ctx.quadraticCurveTo(w * 0.72, h * 0.85, w, h * 0.91);
      ctx.lineTo(w, h);
      ctx.lineTo(0, h);
      ctx.closePath();
      ctx.fill();

      const sandLight = ctx.createRadialGradient(w * 0.50, h * 0.90, 12, w * 0.50, h * 0.92, w * 0.34);
      sandLight.addColorStop(0, 'rgba(220, 212, 188, 0.26)');
      sandLight.addColorStop(1, 'rgba(220, 212, 188, 0)');
      ctx.fillStyle = sandLight;
      ctx.fillRect(0, h * 0.82, w, h * 0.18);
      ctx.restore();
    }

    drawFloorCaustics(ctx, w, h) {
      ctx.save();
      ctx.globalCompositeOperation = 'screen';
      for (let i = 0; i < 6; i++) {
        const cx = (0.28 + i * 0.10 + Math.sin(this.time * 0.9 + i * 1.4) * 0.03) * w;
        const cy = (0.87 + Math.cos(this.time * 0.7 + i) * 0.018) * h;
        const rx = 28 + Math.sin(this.time * 1.3 + i) * 8;
        const alpha = 0.065 + 0.035 * Math.sin(this.time * 1.7 + i * 2.1);
        const g = ctx.createRadialGradient(cx, cy, 1, cx, cy, rx);
        g.addColorStop(0, `rgba(218, 245, 240, ${alpha})`);
        g.addColorStop(1, 'rgba(218, 245, 240, 0)');
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.ellipse(cx, cy, rx, rx * 0.32, 0, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
    }

    drawFish(ctx, f, w, h) {
      const x = f.x * w;
      const y = f.y * h;
      const scale = f.z * clamp(w / 920, 0.62, 1.25);
      const len = f.size * scale;

      const pitch = clamp(Math.atan2(f.vy, Math.abs(f.vx) + 0.018), -0.34, 0.34);
      const flipX = Math.abs(f.turnFlip) < 0.14 ? (f.turnFlip >= 0 ? 0.14 : -0.14) : f.turnFlip;

      const tailWag = Math.sin(f.phase) * (len * 0.17);
      const bodyBend = Math.sin(f.phase - 0.9) * (len * 0.045);
      const pecFlutter = Math.sin(f.phase * 1.6 + 1.2) * 0.32;

      ctx.save();
      ctx.translate(x, y);
      ctx.scale(flipX, 1);
      ctx.rotate(pitch);

      if (f.z < 0.88) {
        ctx.globalAlpha = 0.84;
      }

      if (f.species === 'neon') {
        this.paintNeonTetra(ctx, len, bodyBend, tailWag, pecFlutter);
      } else if (f.species === 'rasbora') {
        this.paintHarlequinRasbora(ctx, len, bodyBend, tailWag, pecFlutter);
      } else {
        this.paintVeilGuppy(ctx, len, bodyBend, tailWag, pecFlutter, f.phase);
      }

      ctx.restore();
    }

    paintNeonTetra(ctx, L, bend, wag, pec) {
      const H = L * 0.29;
      ctx.fillStyle = 'rgba(210, 238, 245, 0.44)';
      ctx.beginPath();
      ctx.moveTo(-L * 0.44, bend * 0.6);
      ctx.quadraticCurveTo(-L * 0.62, -H * 0.95 + wag * 0.85, -L * 0.78, -H * 1.15 + wag);
      ctx.quadraticCurveTo(-L * 0.64, wag * 0.65, -L * 0.59, wag * 0.65);
      ctx.quadraticCurveTo(-L * 0.64, wag * 0.65, -L * 0.77, H * 1.12 + wag);
      ctx.quadraticCurveTo(-L * 0.60, H * 0.92 + wag * 0.85, -L * 0.44, bend * 0.6);
      ctx.closePath();
      ctx.fill();

      ctx.fillStyle = 'rgba(220, 245, 248, 0.38)';
      ctx.beginPath();
      ctx.moveTo(L * 0.04, -H * 0.82);
      ctx.quadraticCurveTo(-L * 0.06, -H * 1.72, -L * 0.20, -H * 0.74);
      ctx.closePath();
      ctx.fill();

      ctx.beginPath();
      ctx.moveTo(-L * 0.05, H * 0.78);
      ctx.quadraticCurveTo(-L * 0.18, H * 1.48, -L * 0.34, H * 0.48 + bend * 0.4);
      ctx.closePath();
      ctx.fill();

      const bodyGrad = ctx.createLinearGradient(0, -H, 0, H);
      bodyGrad.addColorStop(0.0, '#627B74');
      bodyGrad.addColorStop(0.42, '#C7D9D8');
      bodyGrad.addColorStop(0.75, '#E4ECEC');
      bodyGrad.addColorStop(1.0, '#A8B8B6');
      ctx.fillStyle = bodyGrad;
      ctx.beginPath();
      ctx.moveTo(L * 0.50, 0);
      ctx.bezierCurveTo(L * 0.34, -H * 1.04, -L * 0.12, -H * 0.98 + bend * 0.3, -L * 0.47, bend * 0.6);
      ctx.bezierCurveTo(-L * 0.12, H * 0.98 + bend * 0.3, L * 0.34, H * 1.02, L * 0.50, 0);
      ctx.closePath();
      ctx.fill();

      ctx.save();
      ctx.clip();
      const redGrad = ctx.createLinearGradient(-L * 0.46, 0, L * 0.12, 0);
      redGrad.addColorStop(0, '#E63946');
      redGrad.addColorStop(0.7, '#F24C4E');
      redGrad.addColorStop(1, 'rgba(242, 76, 78, 0)');
      ctx.fillStyle = redGrad;
      ctx.beginPath();
      ctx.ellipse(-L * 0.19, H * 0.44 + bend * 0.3, L * 0.33, H * 0.52, -0.06, 0, Math.PI * 2);
      ctx.fill();

      const neonGrad = ctx.createLinearGradient(L * 0.38, -H * 0.18, -L * 0.36, 0);
      neonGrad.addColorStop(0, '#7CF6FF');
      neonGrad.addColorStop(0.55, '#29D4EE');
      neonGrad.addColorStop(1, 'rgba(41, 212, 238, 0.18)');
      ctx.strokeStyle = neonGrad;
      ctx.lineWidth = H * 0.40;
      ctx.lineCap = 'round';
      ctx.beginPath();
      ctx.moveTo(L * 0.37, -H * 0.16);
      ctx.quadraticCurveTo(0, -H * 0.24 + bend * 0.2, -L * 0.34, -H * 0.04 + bend * 0.5);
      ctx.stroke();

      ctx.strokeStyle = 'rgba(255, 255, 255, 0.32)';
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(L * 0.28, -H * 0.58);
      ctx.quadraticCurveTo(-L * 0.02, -H * 0.65, -L * 0.28, -H * 0.34);
      ctx.stroke();
      ctx.restore();

      ctx.save();
      ctx.translate(L * 0.15, H * 0.30);
      ctx.rotate(0.55 + pec);
      ctx.fillStyle = 'rgba(220, 245, 248, 0.45)';
      ctx.beginPath();
      ctx.ellipse(-L * 0.07, 0, L * 0.09, H * 0.20, 0.15, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();

      this.paintEye(ctx, L * 0.33, -H * 0.12, H * 0.30, '#8CF2FF');
    }

    paintHarlequinRasbora(ctx, L, bend, wag, pec) {
      const H = L * 0.35;
      const tailGrad = ctx.createLinearGradient(-L * 0.42, 0, -L * 0.78, 0);
      tailGrad.addColorStop(0, 'rgba(232, 134, 96, 0.65)');
      tailGrad.addColorStop(1, 'rgba(248, 212, 192, 0.24)');
      ctx.fillStyle = tailGrad;
      ctx.beginPath();
      ctx.moveTo(-L * 0.42, bend * 0.55);
      ctx.quadraticCurveTo(-L * 0.60, -H * 0.92 + wag * 0.85, -L * 0.78, -H * 1.06 + wag);
      ctx.lineTo(-L * 0.58, wag * 0.55);
      ctx.lineTo(-L * 0.77, H * 1.04 + wag);
      ctx.quadraticCurveTo(-L * 0.58, H * 0.88 + wag * 0.85, -L * 0.42, bend * 0.55);
      ctx.closePath();
      ctx.fill();

      ctx.fillStyle = 'rgba(235, 145, 104, 0.48)';
      ctx.beginPath();
      ctx.moveTo(L * 0.02, -H * 0.84);
      ctx.quadraticCurveTo(-L * 0.08, -H * 1.66, -L * 0.22, -H * 0.68);
      ctx.closePath();
      ctx.fill();

      ctx.beginPath();
      ctx.moveTo(-L * 0.06, H * 0.76);
      ctx.quadraticCurveTo(-L * 0.18, H * 1.38, -L * 0.32, H * 0.46 + bend * 0.4);
      ctx.closePath();
      ctx.fill();

      const bodyGrad = ctx.createLinearGradient(0, -H, 0, H);
      bodyGrad.addColorStop(0.0, '#9E6E52');
      bodyGrad.addColorStop(0.36, '#DFAC8E');
      bodyGrad.addColorStop(0.68, '#EED6C4');
      bodyGrad.addColorStop(1.0, '#C2AE9E');
      ctx.fillStyle = bodyGrad;
      ctx.beginPath();
      ctx.moveTo(L * 0.49, 0);
      ctx.bezierCurveTo(L * 0.30, -H * 1.08, -L * 0.10, -H * 0.96 + bend * 0.3, -L * 0.45, bend * 0.55);
      ctx.bezierCurveTo(-L * 0.10, H * 0.96 + bend * 0.3, L * 0.30, H * 1.06, L * 0.49, 0);
      ctx.closePath();
      ctx.fill();

      ctx.save();
      ctx.clip();
      const wedgeGrad = ctx.createLinearGradient(L * 0.04, 0, -L * 0.44, 0);
      wedgeGrad.addColorStop(0, '#1D222B');
      wedgeGrad.addColorStop(0.75, '#12161D');
      wedgeGrad.addColorStop(1, 'rgba(18, 22, 29, 0.75)');
      ctx.fillStyle = wedgeGrad;
      ctx.beginPath();
      ctx.moveTo(L * 0.04, -H * 0.34);
      ctx.quadraticCurveTo(-L * 0.18, -H * 0.12 + bend * 0.3, -L * 0.45, bend * 0.55);
      ctx.quadraticCurveTo(-L * 0.18, H * 0.30 + bend * 0.3, -L * 0.03, H * 0.48);
      ctx.quadraticCurveTo(L * 0.03, H * 0.08, L * 0.04, -H * 0.34);
      ctx.closePath();
      ctx.fill();

      ctx.strokeStyle = 'rgba(255, 226, 200, 0.42)';
      ctx.lineWidth = 1.4;
      ctx.beginPath();
      ctx.moveTo(L * 0.34, -H * 0.42);
      ctx.quadraticCurveTo(0, -H * 0.56, -L * 0.26, -H * 0.28);
      ctx.stroke();
      ctx.restore();

      ctx.save();
      ctx.translate(L * 0.16, H * 0.28);
      ctx.rotate(0.5 + pec);
      ctx.fillStyle = 'rgba(246, 220, 205, 0.42)';
      ctx.beginPath();
      ctx.ellipse(-L * 0.07, 0, L * 0.10, H * 0.22, 0.12, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();

      this.paintEye(ctx, L * 0.33, -H * 0.10, H * 0.26, '#E8C698');
    }

    paintVeilGuppy(ctx, L, bend, wag, pec, phase) {
      const H = L * 0.25;
      const wag2 = Math.sin(phase - 1.1) * (L * 0.22);

      const veilGrad = ctx.createLinearGradient(-L * 0.34, 0, -L * 1.02, wag2);
      veilGrad.addColorStop(0.0, 'rgba(240, 212, 152, 0.85)');
      veilGrad.addColorStop(0.55, 'rgba(235, 174, 118, 0.62)');
      veilGrad.addColorStop(1.0, 'rgba(252, 236, 204, 0.28)');
      ctx.fillStyle = veilGrad;
      ctx.beginPath();
      ctx.moveTo(-L * 0.34, bend * 0.5);
      ctx.bezierCurveTo(-L * 0.58, -H * 1.6 + wag * 0.8, -L * 0.84, -H * 2.1 + wag2, -L * 1.02, -H * 1.2 + wag2);
      ctx.quadraticCurveTo(-L * 0.96, wag2 * 1.05, -L * 1.00, H * 1.25 + wag2);
      ctx.bezierCurveTo(-L * 0.82, H * 2.1 + wag2, -L * 0.56, H * 1.55 + wag * 0.8, -L * 0.34, bend * 0.5);
      ctx.closePath();
      ctx.fill();

      ctx.strokeStyle = 'rgba(255, 244, 224, 0.28)';
      ctx.lineWidth = 0.8;
      for (let r = -2; r <= 2; r++) {
        ctx.beginPath();
        ctx.moveTo(-L * 0.36, bend * 0.5);
        ctx.quadraticCurveTo(-L * 0.68, r * H * 0.55 + wag * 0.8, -L * 0.96, r * H * 0.65 + wag2);
        ctx.stroke();
      }

      ctx.fillStyle = 'rgba(244, 214, 158, 0.54)';
      ctx.beginPath();
      ctx.moveTo(L * 0.04, -H * 0.76);
      ctx.quadraticCurveTo(-L * 0.18, -H * 2.15 + wag * 0.35, -L * 0.42, -H * 0.72 + bend * 0.5);
      ctx.closePath();
      ctx.fill();

      const bodyGrad = ctx.createLinearGradient(L * 0.48, -H, -L * 0.38, H);
      bodyGrad.addColorStop(0.0, '#D8C79F');
      bodyGrad.addColorStop(0.45, '#F5EBD4');
      bodyGrad.addColorStop(0.85, '#E2BA84');
      bodyGrad.addColorStop(1.0, '#B89668');
      ctx.fillStyle = bodyGrad;
      ctx.beginPath();
      ctx.moveTo(L * 0.48, -H * 0.06);
      ctx.bezierCurveTo(L * 0.28, -H * 0.94, -L * 0.08, -H * 0.84 + bend * 0.3, -L * 0.38, bend * 0.5);
      ctx.bezierCurveTo(-L * 0.08, H * 0.84 + bend * 0.3, L * 0.28, H * 0.98, L * 0.48, -H * 0.06);
      ctx.closePath();
      ctx.fill();

      ctx.save();
      ctx.translate(L * 0.14, H * 0.28);
      ctx.rotate(0.55 + pec);
      ctx.fillStyle = 'rgba(255, 245, 224, 0.48)';
      ctx.beginPath();
      ctx.ellipse(-L * 0.06, 0, L * 0.09, H * 0.24, 0.1, 0, Math.PI * 2);
      ctx.fill();
      ctx.restore();

      this.paintEye(ctx, L * 0.32, -H * 0.12, H * 0.30, '#F0DFB8');
    }

    paintEye(ctx, ex, ey, er, irisColor) {
      ctx.fillStyle = irisColor;
      ctx.beginPath();
      ctx.arc(ex, ey, er, 0, Math.PI * 2);
      ctx.fill();

      ctx.fillStyle = '#0A0D10';
      ctx.beginPath();
      ctx.arc(ex + er * 0.12, ey, er * 0.58, 0, Math.PI * 2);
      ctx.fill();

      ctx.fillStyle = 'rgba(255, 255, 255, 0.88)';
      ctx.beginPath();
      ctx.arc(ex + er * 0.24, ey - er * 0.24, er * 0.24, 0, Math.PI * 2);
      ctx.fill();
    }

    drawParticlesAndBubbles(ctx, w, h, surfY) {
      ctx.save();
      for (const p of this.particles) {
        if (p.ny * h < surfY + 6) continue;
        ctx.fillStyle = `rgba(225, 242, 238, ${p.alpha})`;
        ctx.beginPath();
        ctx.arc(p.nx * w, p.ny * h, p.r, 0, Math.PI * 2);
        ctx.fill();
      }

      for (const b of this.bubbles) {
        const bx = b.nx * w;
        const by = b.ny * h;
        if (by < surfY + 4) continue;
        ctx.strokeStyle = 'rgba(220, 248, 246, 0.42)';
        ctx.fillStyle = 'rgba(220, 248, 246, 0.09)';
        ctx.lineWidth = 0.9;
        ctx.beginPath();
        ctx.arc(bx, by, b.r, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();

        ctx.fillStyle = 'rgba(255, 255, 255, 0.72)';
        ctx.beginPath();
        ctx.arc(bx - b.r * 0.32, by - b.r * 0.32, Math.max(0.5, b.r * 0.26), 0, Math.PI * 2);
        ctx.fill();
      }

      for (const g of this.pellets) {
        ctx.fillStyle = `rgba(218, 174, 114, ${clamp(g.life, 0, 0.92)})`;
        ctx.beginPath();
        ctx.arc(g.nx * w, g.ny * h, g.r, 0, Math.PI * 2);
        ctx.fill();
      }
      ctx.restore();
    }
  }

  // Global lightweight drag-start helper for Object Library items
  document.addEventListener('dragstart', (ev) => {
    const item = ev.target && ev.target.closest ? ev.target.closest('[data-aq-drag-type]') : null;
    if (item) {
      const objType = item.getAttribute('data-aq-drag-type');
      window.__aqDragType = objType;
      if (ev.dataTransfer) {
        try {
          ev.dataTransfer.setData('text/plain', objType);
          ev.dataTransfer.effectAllowed = 'copy';
        } catch (_e) {}
      }
    }
  });

  document.addEventListener('dragend', () => {
    window.__aqDragType = null;
  });

  function scanAndMount() {
    const nodes = document.querySelectorAll('canvas.aq-live-canvas');
    nodes.forEach((canvas) => {
      if (!INSTANCES.has(canvas)) {
        INSTANCES.set(canvas, new AquascapeRenderer(canvas));
      }
    });
  }

  function initWatcher() {
    scanAndMount();
    const domObs = new MutationObserver(() => scanAndMount());
    domObs.observe(document.body, { childList: true, subtree: true });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initWatcher);
  } else {
    initWatcher();
  }
})();
