/* ============================================================================
   AquaSense V7 — Aquascape Studio Decoration Catalog & Procedural Renderer
   23 visually distinct freshwater-compatible decorations across 5 categories
   Shared by the live 60 FPS Canvas Aquarium AND Object Library Thumbnails
   ============================================================================ */

(function () {
  'use strict';

  const CATALOG_META = {
    // A. ROCKS
    small_stone: { category: 'rocks', label: 'Batu Sungai Kecil', defaultLayer: 'foreground', rx: 30, ry: 18, solid: true },
    medium_rock: { category: 'rocks', label: 'Batu Aquascape', defaultLayer: 'midground', rx: 56, ry: 38, solid: true },
    large_rock: { category: 'rocks', label: 'Batu Dekoratif Besar', defaultLayer: 'midground', rx: 82, ry: 56, solid: true },
    seiryu_rock: { category: 'rocks', label: 'Batu Seiryu', defaultLayer: 'midground', rx: 68, ry: 48, solid: true },
    lava_rock: { category: 'rocks', label: 'Batu Lava Vulkanik', defaultLayer: 'midground', rx: 64, ry: 46, solid: true },
    rock_cluster: { category: 'rocks', label: 'Gugusan Batu', defaultLayer: 'midground', rx: 86, ry: 52, solid: true },

    // B. CORAL DECORATIONS (Ornamen Dekoratif Air Tawar)
    branching_coral_ornament: { category: 'coral', label: 'Ornamen Karang Bercabang', defaultLayer: 'midground', rx: 56, ry: 54, solid: true },
    rounded_coral_ornament: { category: 'coral', label: 'Ornamen Karang Bulat', defaultLayer: 'midground', rx: 48, ry: 38, solid: true },
    reef_arch_ornament: { category: 'coral', label: 'Lengkungan Karang', defaultLayer: 'midground', rx: 74, ry: 52, solid: true },
    fan_ornament: { category: 'coral', label: 'Ornamen Kipas Air', defaultLayer: 'background', rx: 46, ry: 54, solid: false },

    // C. DRIFTWOOD
    spider_wood: { category: 'driftwood', label: 'Kayu Spider Wood', defaultLayer: 'midground', rx: 105, ry: 72, solid: true },
    branching_wood: { category: 'driftwood', label: 'Kayu Bercabang', defaultLayer: 'midground', rx: 84, ry: 68, solid: true },
    curved_wood: { category: 'driftwood', label: 'Kayu Melengkung', defaultLayer: 'midground', rx: 82, ry: 40, solid: true },
    small_roots: { category: 'driftwood', label: 'Akar Kayu Kecil', defaultLayer: 'foreground', rx: 52, ry: 30, solid: false },

    // D. AQUATIC PLANTS
    anubias: { category: 'plants', label: 'Anubias', defaultLayer: 'midground', rx: 50, ry: 40, solid: false },
    java_fern: { category: 'plants', label: 'Java Fern', defaultLayer: 'midground', rx: 52, ry: 68, solid: false },
    aquarium_moss: { category: 'plants', label: 'Lumut Akuarium', defaultLayer: 'foreground', rx: 52, ry: 22, solid: false },
    vallisneria: { category: 'plants', label: 'Vallisneria', defaultLayer: 'background', rx: 54, ry: 115, solid: false },
    cryptocoryne: { category: 'plants', label: 'Cryptocoryne', defaultLayer: 'midground', rx: 48, ry: 46, solid: false },
    hairgrass: { category: 'plants', label: 'Rumput Depan', defaultLayer: 'foreground', rx: 46, ry: 26, solid: false },

    // E. DECORATIONS
    stone_cave: { category: 'decorations', label: 'Gua Batu Mini', defaultLayer: 'midground', rx: 70, ry: 46, solid: true },
    wood_shelter: { category: 'decorations', label: 'Lorong Kayu Alami', defaultLayer: 'midground', rx: 74, ry: 36, solid: true },
    pebble_path: { category: 'decorations', label: 'Hamparan Kerikil', defaultLayer: 'foreground', rx: 72, ry: 20, solid: false },
  };

  function getMeta(type) {
    return CATALOG_META[type] || CATALOG_META.medium_rock;
  }

  function lerp(a, b, t) {
    return a + (b - a) * t;
  }

  function evalQuad(pts, t) {
    const omt = 1 - t;
    return {
      x: omt * omt * pts[0].x + 2 * omt * t * pts[1].x + t * t * pts[2].x,
      y: omt * omt * pts[0].y + 2 * omt * t * pts[1].y + t * t * pts[2].y,
    };
  }

  function drawTaperedBranch(ctx, pts, wStart, wEnd, darkRgb, midRgb, lightRgb) {
    const steps = 20;
    const leftPts = [];
    const rightPts = [];
    const spine = [];
    for (let i = 0; i <= steps; i++) {
      const t = i / steps;
      const p = evalQuad(pts, t);
      const pN = evalQuad(pts, Math.min(1, t + 0.03));
      const pP = evalQuad(pts, Math.max(0, t - 0.03));
      const dx = pN.x - pP.x;
      const dy = pN.y - pP.y;
      const mag = Math.hypot(dx, dy) || 1;
      const nx = -dy / mag;
      const ny = dx / mag;
      const hw = lerp(wStart, wEnd, t) * 0.5;
      spine.push({ x: p.x, y: p.y, hw });
      leftPts.push({ x: p.x + nx * hw, y: p.y + ny * hw });
      rightPts.push({ x: p.x - nx * hw, y: p.y - ny * hw });
    }
    const grad = ctx.createLinearGradient(pts[0].x, pts[0].y, pts[2].x, pts[2].y);
    grad.addColorStop(0, darkRgb);
    grad.addColorStop(0.55, midRgb);
    grad.addColorStop(1, darkRgb);
    ctx.fillStyle = grad;
    ctx.beginPath();
    ctx.moveTo(leftPts[0].x, leftPts[0].y);
    for (let i = 1; i < leftPts.length; i++) ctx.lineTo(leftPts[i].x, leftPts[i].y);
    for (let i = rightPts.length - 1; i >= 0; i--) ctx.lineTo(rightPts[i].x, rightPts[i].y);
    ctx.closePath();
    ctx.fill();

    ctx.strokeStyle = lightRgb;
    ctx.lineWidth = Math.max(1, wStart * 0.14);
    ctx.lineCap = 'round';
    ctx.beginPath();
    for (let i = 0; i < spine.length; i++) {
      const s = spine[i];
      if (i === 0) ctx.moveTo(s.x, s.y - s.hw * 0.42);
      else ctx.lineTo(s.x, s.y - s.hw * 0.42);
    }
    ctx.stroke();
  }

  function drawFacetedRock(ctx, poly, lightCol, midCol, darkCol, ridgeAlpha) {
    let minY = Infinity, maxY = -Infinity;
    for (const p of poly) {
      if (p[1] < minY) minY = p[1];
      if (p[1] > maxY) maxY = p[1];
    }
    const g = ctx.createLinearGradient(-15, minY, 20, maxY);
    g.addColorStop(0, lightCol);
    g.addColorStop(0.52, midCol);
    g.addColorStop(1, darkCol);
    ctx.fillStyle = g;
    ctx.beginPath();
    poly.forEach((p, idx) => {
      if (idx === 0) ctx.moveTo(p[0], p[1]);
      else ctx.lineTo(p[0], p[1]);
    });
    ctx.closePath();
    ctx.fill();

    ctx.strokeStyle = `rgba(220, 232, 228, ${ridgeAlpha || 0.22})`;
    ctx.lineWidth = 1.2;
    ctx.beginPath();
    ctx.moveTo(poly[0][0], poly[0][1]);
    ctx.lineTo(poly[1][0], poly[1][1]);
    if (poly[2]) ctx.lineTo(poly[2][0], poly[2][1]);
    ctx.stroke();
  }

  function paintLocalShape(ctx, type, time, phaseSeed) {
    const sway = Math.sin(time * 0.95 + phaseSeed);
    const sway2 = Math.cos(time * 0.62 + phaseSeed * 1.3);

    switch (type) {
      // ================== A. ROCKS ==================
      case 'small_stone': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.36)';
        ctx.beginPath();
        ctx.ellipse(0, 11, 26, 7, 0, 0, Math.PI * 2);
        ctx.fill();

        const g1 = ctx.createRadialGradient(-8, -4, 2, 0, 2, 24);
        g1.addColorStop(0, '#78807E');
        g1.addColorStop(0.6, '#4C5454');
        g1.addColorStop(1, '#262C2D');
        ctx.fillStyle = g1;
        ctx.beginPath();
        ctx.ellipse(-6, 2, 18, 11, -0.1, 0, Math.PI * 2);
        ctx.fill();

        const g2 = ctx.createRadialGradient(12, 0, 2, 14, 5, 14);
        g2.addColorStop(0, '#6B726F');
        g2.addColorStop(1, '#2B3132');
        ctx.fillStyle = g2;
        ctx.beginPath();
        ctx.ellipse(14, 5, 11, 7, 0.14, 0, Math.PI * 2);
        ctx.fill();
        break;
      }

      case 'medium_rock': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.42)';
        ctx.beginPath();
        ctx.ellipse(0, 26, 52, 11, 0, 0, Math.PI * 2);
        ctx.fill();
        drawFacetedRock(
          ctx,
          [[-48, 22], [-30, -18], [4, -29], [36, -12], [50, 20], [18, 28], [-22, 27]],
          '#727C7D', '#444D4F', '#202628', 0.24
        );
        // Subtle geological crack line
        ctx.strokeStyle = 'rgba(18, 24, 26, 0.45)';
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.moveTo(-14, -18);
        ctx.lineTo(2, 2);
        ctx.lineTo(22, 18);
        ctx.stroke();
        break;
      }

      case 'large_rock': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.48)';
        ctx.beginPath();
        ctx.ellipse(0, 38, 76, 15, 0, 0, Math.PI * 2);
        ctx.fill();
        drawFacetedRock(
          ctx,
          [[-72, 34], [-54, -20], [-14, -48], [26, -34], [58, -8], [74, 32], [28, 40], [-36, 40]],
          '#748082', '#424B4E', '#1B2123', 0.26
        );
        // Secondary shadowed face
        ctx.fillStyle = 'rgba(16, 22, 24, 0.34)';
        ctx.beginPath();
        ctx.moveTo(-14, -48);
        ctx.lineTo(14, -8);
        ctx.lineTo(28, 40);
        ctx.lineTo(74, 32);
        ctx.lineTo(58, -8);
        ctx.lineTo(26, -34);
        ctx.closePath();
        ctx.fill();
        break;
      }

      case 'seiryu_rock': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.46)';
        ctx.beginPath();
        ctx.ellipse(0, 32, 62, 12, 0, 0, Math.PI * 2);
        ctx.fill();
        drawFacetedRock(
          ctx,
          [[-60, 28], [-40, -18], [-8, -42], [24, -22], [58, 12], [54, 30], [-10, 34]],
          '#7A888C', '#485458', '#1F2629', 0.30
        );
        // Signature white calcite Seiryu veins
        ctx.strokeStyle = 'rgba(224, 236, 236, 0.26)';
        ctx.lineWidth = 1.1;
        ctx.beginPath();
        ctx.moveTo(-26, -12);
        ctx.lineTo(6, 12);
        ctx.lineTo(34, 18);
        ctx.moveTo(-8, -36);
        ctx.lineTo(-14, 14);
        ctx.stroke();
        break;
      }

      case 'lava_rock': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.48)';
        ctx.beginPath();
        ctx.ellipse(0, 32, 58, 12, 0, 0, Math.PI * 2);
        ctx.fill();
        drawFacetedRock(
          ctx,
          [[-54, 28], [-46, -12], [-18, -38], [16, -34], [46, -10], [56, 26], [12, 34], [-28, 33]],
          '#664840', '#3E2B27', '#1D1514', 0.16
        );
        // Volcanic porous craters
        ctx.fillStyle = 'rgba(15, 10, 10, 0.48)';
        const pores = [[-22, -10, 5], [-4, -18, 4], [18, -8, 6], [-12, 8, 5.5], [14, 12, 4.5], [32, 8, 3.8], [-32, 12, 4]];
        for (const [px, py, pr] of pores) {
          ctx.beginPath();
          ctx.ellipse(px, py, pr, pr * 0.72, 0.3, 0, Math.PI * 2);
          ctx.fill();
        }
        break;
      }

      case 'rock_cluster': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.46)';
        ctx.beginPath();
        ctx.ellipse(0, 34, 80, 15, 0, 0, Math.PI * 2);
        ctx.fill();
        drawFacetedRock(
          ctx,
          [[-76, 30], [-56, -24], [-18, -42], [18, -14], [28, 32], [-42, 36]],
          '#6F7D80', '#414C4F', '#1D2426', 0.26
        );
        drawFacetedRock(
          ctx,
          [[4, 34], [22, -8], [52, -14], [76, 18], [70, 34]],
          '#616E70', '#384244', '#1A2022', 0.22
        );
        drawFacetedRock(
          ctx,
          [[-24, 36], [-6, 8], [26, 10], [42, 36]],
          '#5C686A', '#343D3F', '#181E20', 0.20
        );
        break;
      }

      // ================== B. CORAL DECORATIONS (Ornamen Air Tawar) ==================
      case 'branching_coral_ornament': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.40)';
        ctx.beginPath();
        ctx.ellipse(0, 38, 44, 10, 0, 0, Math.PI * 2);
        ctx.fill();
        const branches = [
          [{ x: -4, y: 36 }, { x: -16, y: 6 }, { x: -38, y: -28 }],
          [{ x: -10, y: 18 }, { x: -34, y: 6 }, { x: -46, y: -6 }],
          [{ x: 0, y: 36 }, { x: 2, y: -4 }, { x: -6, y: -44 }],
          [{ x: 2, y: 10 }, { x: 18, y: -12 }, { x: 24, y: -38 }],
          [{ x: 6, y: 34 }, { x: 24, y: 10 }, { x: 44, y: -18 }],
          [{ x: 18, y: 16 }, { x: 38, y: 12 }, { x: 48, y: 2 }],
        ];
        for (const pts of branches) {
          drawTaperedBranch(ctx, pts, 11, 4.5, '#968775', '#C7B8A5', 'rgba(248, 240, 228, 0.42)');
        }
        // Ceramic sandstone base
        drawFacetedRock(ctx, [[-26, 38], [-16, 26], [16, 26], [28, 38]], '#9E907E', '#75695B', '#484038', 0.2);
        break;
      }

      case 'rounded_coral_ornament': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.42)';
        ctx.beginPath();
        ctx.ellipse(0, 26, 44, 10, 0, 0, Math.PI * 2);
        ctx.fill();
        const g = ctx.createRadialGradient(-10, -10, 6, 0, 4, 46);
        g.addColorStop(0, '#D4C7B4');
        g.addColorStop(0.55, '#A69682');
        g.addColorStop(1, '#584E43');
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.arc(0, 16, 38, Math.PI, 0);
        ctx.quadraticCurveTo(38, 28, 0, 28);
        ctx.quadraticCurveTo(-38, 28, -38, 16);
        ctx.closePath();
        ctx.fill();

        // Sculpted natural brain-coral ornament grooves
        ctx.strokeStyle = 'rgba(72, 62, 52, 0.45)';
        ctx.lineWidth = 2.2;
        ctx.lineCap = 'round';
        ctx.beginPath();
        ctx.moveTo(-24, 10); ctx.bezierCurveTo(-14, -4, -4, 12, 6, -6); ctx.quadraticCurveTo(18, -14, 24, 6);
        ctx.moveTo(-18, 20); ctx.bezierCurveTo(-4, 12, 8, 22, 22, 16);
        ctx.moveTo(-12, -10); ctx.quadraticCurveTo(2, -20, 14, -10);
        ctx.stroke();
        break;
      }

      case 'reef_arch_ornament': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.45)';
        ctx.beginPath();
        ctx.ellipse(-42, 34, 24, 8, 0, 0, Math.PI * 2);
        ctx.ellipse(42, 34, 24, 8, 0, 0, Math.PI * 2);
        ctx.fill();

        const g = ctx.createLinearGradient(0, -38, 0, 36);
        g.addColorStop(0, '#C4B7A4');
        g.addColorStop(0.55, '#8E8272');
        g.addColorStop(1, '#4C463E');
        ctx.fillStyle = g;
        ctx.beginPath();
        ctx.moveTo(-64, 34);
        ctx.bezierCurveTo(-66, -18, -34, -42, 0, -40);
        ctx.bezierCurveTo(36, -42, 66, -18, 64, 34);
        ctx.lineTo(34, 34);
        ctx.bezierCurveTo(34, -4, 18, -14, 0, -14);
        ctx.bezierCurveTo(-18, -14, -34, -4, -34, 34);
        ctx.closePath();
        ctx.fill();

        ctx.strokeStyle = 'rgba(240, 232, 218, 0.28)';
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.moveTo(-48, -12);
        ctx.quadraticCurveTo(0, -42, 48, -12);
        ctx.stroke();
        break;
      }

      case 'fan_ornament': {
        ctx.save();
        ctx.strokeStyle = 'rgba(196, 178, 152, 0.72)';
        ctx.lineCap = 'round';
        const ribs = [-0.75, -0.45, -0.18, 0.08, 0.35, 0.65];
        for (const a of ribs) {
          ctx.lineWidth = 2.6;
          ctx.beginPath();
          ctx.moveTo(0, 38);
          const tx = Math.sin(a) * 52 + sway * 1.5;
          const ty = 38 - Math.cos(a) * 76;
          ctx.quadraticCurveTo(tx * 0.45, 4, tx, ty);
          ctx.stroke();
          // Fine delicate cross-veins
          ctx.lineWidth = 1;
          ctx.strokeStyle = 'rgba(220, 205, 182, 0.36)';
          for (let k = 1; k <= 3; k++) {
            const f = k * 0.25;
            ctx.beginPath();
            ctx.moveTo(tx * f, 38 - (38 - ty) * f);
            ctx.lineTo(tx * f + (a >= 0 ? 10 : -10), 38 - (38 - ty) * f - 8);
            ctx.stroke();
          }
          ctx.strokeStyle = 'rgba(196, 178, 152, 0.72)';
        }
        ctx.restore();
        break;
      }

      // ================== C. DRIFTWOOD ==================
      case 'spider_wood': {
        drawTaperedBranch(ctx, [{ x: -82, y: 42 }, { x: -12, y: -12 }, { x: 98, y: 6 }], 26, 6, '#39281D', '#523A2A', 'rgba(176, 148, 112, 0.30)');
        drawTaperedBranch(ctx, [{ x: -38, y: 12 }, { x: 18, y: -32 }, { x: 76, y: -62 }], 15, 3, '#3F2D21', '#5B4230', 'rgba(182, 154, 118, 0.28)');
        drawTaperedBranch(ctx, [{ x: -56, y: 20 }, { x: -84, y: -20 }, { x: -66, y: -56 }], 11, 2.5, '#342419', '#4A3425', 'rgba(166, 138, 104, 0.24)');
        drawTaperedBranch(ctx, [{ x: -34, y: 22 }, { x: 6, y: 36 }, { x: 46, y: 54 }], 12, 3.2, '#2F2016', '#463123', 'rgba(155, 128, 96, 0.22)');
        break;
      }

      case 'branching_wood': {
        drawTaperedBranch(ctx, [{ x: -56, y: 48 }, { x: -16, y: 8 }, { x: 18, y: -54 }], 24, 5, '#3A291E', '#573F2D', 'rgba(180, 152, 118, 0.30)');
        drawTaperedBranch(ctx, [{ x: -18, y: 8 }, { x: 26, y: -6 }, { x: 72, y: -32 }], 14, 3.5, '#3D2B1F', '#5C4330', 'rgba(180, 152, 118, 0.26)');
        drawTaperedBranch(ctx, [{ x: -24, y: 16 }, { x: -56, y: -12 }, { x: -70, y: -42 }], 12, 3, '#332318', '#4B3627', 'rgba(165, 138, 105, 0.22)');
        break;
      }

      case 'curved_wood': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.38)';
        ctx.beginPath();
        ctx.ellipse(0, 26, 70, 11, 0, 0, Math.PI * 2);
        ctx.fill();
        drawTaperedBranch(ctx, [{ x: -74, y: 22 }, { x: -6, y: -28 }, { x: 74, y: 18 }], 20, 13, '#38271C', '#563D2B', 'rgba(186, 158, 124, 0.32)');
        drawTaperedBranch(ctx, [{ x: 14, y: -8 }, { x: 42, y: -24 }, { x: 64, y: -16 }], 9, 3, '#3E2C20', '#5A412F', 'rgba(180, 152, 118, 0.24)');
        break;
      }

      case 'small_roots': {
        drawTaperedBranch(ctx, [{ x: -42, y: 14 }, { x: -4, y: -8 }, { x: 42, y: 12 }], 10, 3, '#3C2A1E', '#573E2C', 'rgba(176, 148, 112, 0.28)');
        drawTaperedBranch(ctx, [{ x: -14, y: 0 }, { x: 6, y: -18 }, { x: 28, y: -14 }], 6.5, 2, '#3C2A1E', '#573E2C', 'rgba(176, 148, 112, 0.22)');
        drawTaperedBranch(ctx, [{ x: -20, y: 4 }, { x: -34, y: -12 }, { x: -44, y: -10 }], 6, 2, '#342419', '#4A3425', 'rgba(165, 138, 105, 0.2)');
        break;
      }

      // ================== D. AQUATIC PLANTS ==================
      case 'anubias': {
        const leaves = [
          { a: -2.25, len: 42, wid: 19, p: 0.2 },
          { a: -1.68, len: 48, wid: 21, p: 1.1 },
          { a: -1.10, len: 41, wid: 18, p: 2.0 },
          { a: -2.62, len: 34, wid: 15, p: 2.7 },
          { a: -0.68, len: 35, wid: 15, p: 0.8 },
        ];
        for (const l of leaves) {
          ctx.save();
          ctx.rotate(l.a + Math.sin(time * 0.95 + phaseSeed + l.p) * 0.06);
          const grad = ctx.createLinearGradient(0, 0, l.len, 0);
          grad.addColorStop(0, '#1B4332');
          grad.addColorStop(0.55, '#2D6A4F');
          grad.addColorStop(1, '#40916C');
          ctx.fillStyle = grad;
          ctx.beginPath();
          ctx.moveTo(0, 0);
          ctx.bezierCurveTo(l.len * 0.26, -l.wid * 0.72, l.len * 0.78, -l.wid * 0.54, l.len, 0);
          ctx.bezierCurveTo(l.len * 0.78, l.wid * 0.54, l.len * 0.26, l.wid * 0.72, 0, 0);
          ctx.closePath();
          ctx.fill();
          ctx.strokeStyle = 'rgba(158, 218, 180, 0.34)';
          ctx.lineWidth = 1;
          ctx.beginPath();
          ctx.moveTo(3, 0);
          ctx.lineTo(l.len * 0.86, 0);
          ctx.stroke();
          ctx.restore();
        }
        break;
      }

      case 'java_fern': {
        const fronds = [
          { dx: -16, h: 92, lean: -22, w: 12, p: 0.3 },
          { dx: -6, h: 112, lean: -8, w: 14, p: 1.4 },
          { dx: 4, h: 106, lean: 10, w: 13, p: 2.2 },
          { dx: 16, h: 86, lean: 24, w: 11, p: 3.1 },
        ];
        for (const f of fronds) {
          const tipX = f.dx + f.lean + Math.sin(time * 0.85 + phaseSeed + f.p) * 8;
          const tipY = 26 - f.h;
          const grad = ctx.createLinearGradient(f.dx, 26, tipX, tipY);
          grad.addColorStop(0, '#1E462C');
          grad.addColorStop(0.6, '#367448');
          grad.addColorStop(1, '#589C66');
          ctx.fillStyle = grad;
          ctx.beginPath();
          ctx.moveTo(f.dx - 2, 26);
          ctx.bezierCurveTo(f.dx - f.w, 26 - f.h * 0.35, tipX - f.w * 0.8, 26 - f.h * 0.72, tipX, tipY);
          ctx.bezierCurveTo(tipX + f.w * 0.8, 26 - f.h * 0.72, f.dx + f.w, 26 - f.h * 0.35, f.dx + 2, 26);
          ctx.closePath();
          ctx.fill();
          ctx.strokeStyle = 'rgba(170, 224, 178, 0.25)';
          ctx.lineWidth = 1;
          ctx.beginPath();
          ctx.moveTo(f.dx, 24);
          ctx.quadraticCurveTo((f.dx + tipX) * 0.5, 26 - f.h * 0.5, tipX, tipY + 6);
          ctx.stroke();
        }
        break;
      }

      case 'aquarium_moss': {
        const puffs = [
          [-30, 6, 22, 13, '#255234'],
          [-10, 0, 26, 15, '#2E6640'],
          [14, 2, 25, 14, '#2A5C3A'],
          [32, 7, 19, 11, '#234C30'],
          [0, 6, 24, 12, '#3B7C4E'],
        ];
        for (const [px, py, rx, ry, col] of puffs) {
          ctx.fillStyle = col;
          ctx.beginPath();
          ctx.ellipse(px, py, rx, ry, 0, 0, Math.PI * 2);
          ctx.fill();
        }
        // Fine velvety moss highlights
        ctx.fillStyle = 'rgba(130, 198, 136, 0.34)';
        for (let i = -32; i <= 32; i += 8) {
          ctx.beginPath();
          ctx.arc(i + sway * 0.8, -4 + Math.abs(i) * 0.14, 3.2, 0, Math.PI * 2);
          ctx.fill();
        }
        break;
      }

      case 'vallisneria': {
        const blades = [
          { x: -34, h: 175, w: 6.5, lean: -14, p: 0.2 },
          { x: -22, h: 210, w: 7.5, lean: -6, p: 1.0 },
          { x: -10, h: 196, w: 6.5, lean: 4, p: 1.9 },
          { x: 4, h: 222, w: 8, lean: 8, p: 2.6 },
          { x: 18, h: 188, w: 6.5, lean: 14, p: 3.4 },
          { x: 30, h: 162, w: 6, lean: 20, p: 4.1 },
        ];
        for (const b of blades) {
          const sw = Math.sin(time * 0.78 + phaseSeed + b.p) * 14 + sway2 * 4;
          const tx = b.x + b.lean + sw;
          const ty = 40 - b.h;
          const cx = b.x + (tx - b.x) * 0.45 + sw * 0.3;
          const cy = 40 - b.h * 0.52;
          const grad = ctx.createLinearGradient(b.x, 40, tx, ty);
          grad.addColorStop(0, 'rgba(30, 74, 48, 0.85)');
          grad.addColorStop(0.6, 'rgba(54, 118, 72, 0.76)');
          grad.addColorStop(1, 'rgba(84, 152, 92, 0.58)');
          ctx.fillStyle = grad;
          ctx.beginPath();
          ctx.moveTo(b.x - b.w * 0.5, 40);
          ctx.quadraticCurveTo(cx - b.w * 0.45, cy, tx, ty);
          ctx.quadraticCurveTo(cx + b.w * 0.45, cy, b.x + b.w * 0.5, 40);
          ctx.closePath();
          ctx.fill();
        }
        break;
      }

      case 'cryptocoryne': {
        const leaves = [
          { a: -2.4, len: 46, wid: 14, col: '#5E5636', p: 0.4 },
          { a: -1.9, len: 54, wid: 16, col: '#6E613B', p: 1.2 },
          { a: -1.4, len: 56, wid: 16, col: '#515E38', p: 2.1 },
          { a: -0.95, len: 48, wid: 14, col: '#6B5C3A', p: 2.9 },
          { a: -0.55, len: 40, wid: 12, col: '#4A5635', p: 3.7 },
        ];
        for (const l of leaves) {
          ctx.save();
          ctx.translate(0, 14);
          ctx.rotate(l.a + Math.sin(time * 0.85 + phaseSeed + l.p) * 0.055);
          ctx.fillStyle = l.col;
          ctx.beginPath();
          ctx.moveTo(0, 0);
          ctx.bezierCurveTo(l.len * 0.3, -l.wid * 0.68, l.len * 0.7, -l.wid * 0.48, l.len, 0);
          ctx.bezierCurveTo(l.len * 0.7, l.wid * 0.48, l.len * 0.3, l.wid * 0.68, 0, 0);
          ctx.closePath();
          ctx.fill();
          ctx.strokeStyle = 'rgba(182, 166, 118, 0.34)';
          ctx.lineWidth = 1;
          ctx.beginPath();
          ctx.moveTo(4, 0);
          ctx.lineTo(l.len * 0.85, 0);
          ctx.stroke();
          ctx.restore();
        }
        break;
      }

      case 'hairgrass': {
        ctx.lineCap = 'round';
        for (let i = -36; i <= 36; i += 6) {
          const idx = (i + 36) / 6;
          const hBlade = 22 + ((idx * 17) % 18);
          const lean = ((idx % 5) - 2) * 5;
          const sw = Math.sin(time * 1.35 + phaseSeed + idx * 0.6) * 4.5;
          ctx.strokeStyle = idx % 2 === 0 ? 'rgba(66, 128, 72, 0.82)' : 'rgba(84, 150, 82, 0.76)';
          ctx.lineWidth = 1.6;
          ctx.beginPath();
          ctx.moveTo(i, 12);
          ctx.quadraticCurveTo(i + lean * 0.45, 12 - hBlade * 0.6, i + lean + sw, 12 - hBlade);
          ctx.stroke();
        }
        break;
      }

      // ================== E. DECORATIONS ==================
      case 'stone_cave': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.50)';
        ctx.beginPath();
        ctx.ellipse(0, 32, 66, 13, 0, 0, Math.PI * 2);
        ctx.fill();
        drawFacetedRock(
          ctx,
          [[-64, 30], [-52, -16], [-18, -38], [24, -36], [56, -12], [64, 30]],
          '#6B7576', '#3F4749', '#1D2325', 0.24
        );
        // Deep shaded cave entrance
        const caveGrad = ctx.createRadialGradient(0, 14, 4, 0, 18, 30);
        caveGrad.addColorStop(0, '#04080A');
        caveGrad.addColorStop(1, '#12191C');
        ctx.fillStyle = caveGrad;
        ctx.beginPath();
        ctx.moveTo(-28, 30);
        ctx.bezierCurveTo(-28, -4, 28, -4, 28, 30);
        ctx.closePath();
        ctx.fill();
        break;
      }

      case 'wood_shelter': {
        ctx.fillStyle = 'rgba(4, 10, 12, 0.45)';
        ctx.beginPath();
        ctx.ellipse(0, 22, 68, 12, 0, 0, Math.PI * 2);
        ctx.fill();
        const logGrad = ctx.createLinearGradient(0, -24, 0, 24);
        logGrad.addColorStop(0, '#6B4F3A');
        logGrad.addColorStop(0.5, '#4A3526');
        logGrad.addColorStop(1, '#261A12');
        ctx.fillStyle = logGrad;
        ctx.beginPath();
        ctx.moveTo(-62, -14);
        ctx.quadraticCurveTo(0, -24, 62, -12);
        ctx.quadraticCurveTo(72, 4, 60, 22);
        ctx.quadraticCurveTo(0, 26, -62, 20);
        ctx.quadraticCurveTo(-72, 4, -62, -14);
        ctx.closePath();
        ctx.fill();
        // Hollow dark log opening on right end
        ctx.fillStyle = '#0D0A08';
        ctx.beginPath();
        ctx.ellipse(54, 4, 10, 15, 0.1, 0, Math.PI * 2);
        ctx.fill();
        // Subtle bark grain lines
        ctx.strokeStyle = 'rgba(176, 146, 114, 0.24)';
        ctx.lineWidth = 1.2;
        ctx.beginPath();
        ctx.moveTo(-50, -6); ctx.quadraticCurveTo(0, -14, 42, -6);
        ctx.moveTo(-46, 6); ctx.quadraticCurveTo(0, 2, 38, 6);
        ctx.stroke();
        break;
      }

      case 'pebble_path': {
        const stones = [
          [-52, 2, 11, 5.5, -0.1, '#757063'],
          [-32, -4, 9, 4.5, 0.15, '#8A8474'],
          [-14, 5, 13, 6, -0.05, '#666257'],
          [6, -3, 10, 5, 0.2, '#7D7768'],
          [26, 4, 12, 5.5, -0.15, '#6E695E'],
          [46, -2, 10, 4.5, 0.1, '#847E70'],
          [-4, 10, 8, 4, 0.08, '#5C584F'],
          [34, 11, 7, 3.5, -0.1, '#686459'],
        ];
        for (const [sx, sy, rx, ry, rot, col] of stones) {
          ctx.fillStyle = col;
          ctx.beginPath();
          ctx.ellipse(sx, sy, rx, ry, rot, 0, Math.PI * 2);
          ctx.fill();
        }
        break;
      }

      default:
        paintLocalShape(ctx, 'medium_rock', time, phaseSeed);
        break;
    }
  }

  function hashSeed(id) {
    let h = 0;
    const s = String(id || 'aq');
    for (let i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) | 0;
    return (Math.abs(h) % 628) / 100;
  }

  function drawObject(ctx, obj, w, h, time, opts) {
    const px = obj.x * w;
    const py = obj.y * h;
    const baseScale = Math.min(Math.max(w / 960, 0.52), 1.32);
    const layerScale = obj.layer === 'background' ? 0.88 : obj.layer === 'foreground' ? 1.06 : 1.0;
    const finalScale = (obj.scale || 1) * baseScale * layerScale;
    const rotRad = ((obj.rotation || 0) * Math.PI) / 180;
    const seed = hashSeed(obj.id);

    ctx.save();
    ctx.translate(px, py);
    if (opts && opts.popScale) {
      ctx.scale(opts.popScale, opts.popScale);
    }
    ctx.rotate(rotRad);
    ctx.scale((obj.flip_x ? -1 : 1) * finalScale, finalScale);

    // Subtle atmospheric underwater depth tinting for background objects
    if (opts && typeof opts.alpha === 'number') {
      ctx.globalAlpha = opts.alpha;
    } else if (obj.layer === 'background') {
      ctx.globalAlpha = 0.78;
    }

    paintLocalShape(ctx, obj.object_type, time, seed);
    ctx.restore();
  }

  function renderThumbnail(canvas, objectType) {
    if (!canvas) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const cw = 96;
    const ch = 68;
    canvas.width = cw * dpr;
    canvas.height = ch * dpr;
    ctx.save();
    ctx.scale(dpr, dpr);
    ctx.clearRect(0, 0, cw, ch);

    const meta = getMeta(objectType);
    const maxDim = Math.max(meta.rx * 2.15, meta.ry * 2.15, 64);
    const fitScale = Math.min((cw - 14) / maxDim, (ch - 12) / maxDim, 0.82);

    ctx.translate(cw * 0.5, ch * 0.56);
    if (objectType === 'vallisneria') {
      ctx.translate(0, 14);
      ctx.scale(fitScale * 0.85, fitScale * 0.85);
    } else if (objectType === 'java_fern') {
      ctx.translate(0, 10);
      ctx.scale(fitScale * 0.92, fitScale * 0.92);
    } else {
      ctx.scale(fitScale, fitScale);
    }
    paintLocalShape(ctx, objectType, 4.2, 1.1);
    ctx.restore();
  }

  function scanThumbnails() {
    document.querySelectorAll('canvas.aq-thumb-canvas[data-obj-type]').forEach((el) => {
      if (el.dataset.renderedType !== el.dataset.objType) {
        renderThumbnail(el, el.dataset.objType);
        el.dataset.renderedType = el.dataset.objType;
      }
    });
  }

  window.AquaScapeCatalog = {
    META: CATALOG_META,
    getMeta,
    drawObject,
    renderThumbnail,
    scanThumbnails,
  };

  if (typeof MutationObserver !== 'undefined') {
    const startScan = () => {
      scanThumbnails();
      const obs = new MutationObserver(() => scanThumbnails());
      obs.observe(document.body, { childList: true, subtree: true });
    };
    if (document.readyState === 'loading') {
      document.addEventListener('DOMContentLoaded', startScan);
    } else {
      startScan();
    }
  }
})();
