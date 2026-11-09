<!-- kb_id: ds-viz-v31 | version: 3.1 | status: active | added: 2026-07-19 -->
# Interview Questions — Visualization

**Style:** beginner-detailed · **Count:** 10

Beginner-detailed bank for Visualization.

### Q1. Bar vs line vs scatter?
**Level:** Basic  
**Tags:** charts

**Terms to know:**
- **Bar:** Compare categories.
- **Line:** Trend over ordered time.
- **Scatter:** Relationship of two numerics.

**Answer:**
Match geometry to the question.

**Example:**
monthly revenue → line

**Self-check:** Distribution chart?

### Q2. Why avoid pie charts often?
**Level:** Basic  
**Tags:** pie

**Terms to know:**
- **Pie chart:** Parts of a whole as slices.

**Answer:**
Humans compare angles poorly with many slices; bars are clearer.

**Example:**
12-category pie

**Self-check:** When is a simple 2-slice pie OK?

### Q3. What is chartjunk?
**Level:** Intermediate  
**Tags:** design

**Terms to know:**
- **Chartjunk:** Decorative ink that doesn't show data.

**Answer:**
Remove heavy grid/3D/clipart; maximize data-ink.

**Example:**
excel default effects

**Self-check:** Name two chartjunk examples.

### Q4. Dual axis problems?
**Level:** Intermediate  
**Tags:** axes

**Terms to know:**
- **Dual axis:** Two different y-scales.

**Answer:**
Easy to invent false correlations by scaling tricks.

**Example:**
price vs quantity dual axis

**Self-check:** Safer alternative?

### Q5. How present to executives?
**Level:** Intermediate  
**Tags:** story

**Terms to know:**
- **Insight:** Actionable finding.

**Answer:**
One claim, labeled chart, caveat, decision ask.

**Example:**
Conversion dropped 8% after checkout change

**Self-check:** What metadata always include?

### Q6. Color accessibility?
**Level:** Advanced  
**Tags:** a11y

**Terms to know:**
- **Colorblind-safe:** Palettes readable without relying on red-green alone.

**Answer:**
Don't encode critical info by red/green only; use markers too.

**Example:**
Okabe-Ito palette

**Self-check:** How check?

### Q7. Log scale when?
**Level:** Intermediate  
**Tags:** scale

**Terms to know:**
- **Log scale:** Equal spacing for multiplicative changes.

**Answer:**
Use for heavy skew / orders of magnitude; explain to audience.

**Example:**
city populations

**Self-check:** When log confuses stakeholders?

### Q8. Small multiples?
**Level:** Advanced  
**Tags:** facets

**Terms to know:**
- **Small multiples:** Repeated charts by group.

**Answer:**
Compare patterns across segments without overplotting.

**Example:**
facet by country

**Self-check:** vs one messy scatter with 10 hues?

### Q9. Uncertainty display?
**Level:** Advanced  
**Tags:** error

**Terms to know:**
- **Error bar:** Visual of variability/CI.

**Answer:**
Show CI or prediction intervals when claims involve noise.

**Example:**
bar with 95% CI

**Self-check:** What mistake is 'no overlap ⇒ significant' ?

### Q10. Dashboard vs analysis chart?
**Level:** Intermediate  
**Tags:** product

**Terms to know:**
- **Dashboard:** Ongoing monitoring view.

**Answer:**
Dashboards prioritize scanning KPIs; analysis charts prioritize a single argument.

**Example:**
ops uptime dashboard

**Self-check:** When not dashboard everything?

