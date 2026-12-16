# Research note: cost rates for dry-bulk barges and pushers

Retrieved 2026-12-16. For issue #1105 (dry-bulk costing), part 3: the cited rates. Concept and preliminary design
only; never a quote or a budget. Proposed values: `docs/research/dry-bulk-cost-rates.yaml`. This note changes no
code; the code lane wires the values in later.

## How to read this note

- **cited**: the figure is in the source, which we opened and read. The quote is the source's own words.
- **derived**: plain arithmetic on cited figures, with each step shown.
- **PLACEHOLDER**: no usable public source was found. The value is a stand-in only, and the open question says what
  a yard quote must answer.
- All rates are in **US dollars at 2025 prices** (annual average), because the OVD cost rates are in USD
  (`examples/barge_cost_rates.example.yaml`).
- A yard rate changes with the region, the yard and the market year. Read every rate as a starting point for a
  concept estimate, to be replaced by a yard quote.

## Price conversion

Most good sources give euro prices from an earlier year. We bring them to 2025 USD in two steps.

| Step | Index or rate | Values | Source |
|---|---|---|---|
| EUR, year Y to EUR 2025 | Producer price index, euro area (EA20), NACE C30 "Manufacture of other transport equipment", annual, 2021 = 100 | 2011: 92.6; 2021: 100.0; 2025: 112.1 | Eurostat, table `sts_inpp_a`, read through the Eurostat API on 2026-12-16 |
| EUR 2025 to USD 2025 | ECB euro reference rate, US dollar, annual average | 2025: 1.12998 USD per EUR | ECB Data Portal, series `EXR.A.USD.EUR.SP00.A`, read 2026-12-16 |
| USD, year Y to USD 2025 | US Producer Price Index by industry, ship building and repairing, annual average (Dec 1985 = 100) | 2002: 144.1; 2003: 151.7; 2004: 159.8; 2025: 257.516 | US Bureau of Labor Statistics, series `PCU336611336611`, read through the BLS API on 2026-12-16 |

Factors used below:

- EUR 2011 to USD 2025: 112.1 / 92.6 x 1.12998 = **1.368**.
- EUR 2021 to USD 2025: 112.1 / 100.0 x 1.12998 = **1.267**.
- USD 2002 to USD 2025: 257.516 / 144.1 = **1.787**. USD 2004 to USD 2025: 257.516 / 159.8 = **1.611**.

Limits of this method:

- NACE C30 covers all transport equipment, not ships only. Eurostat publishes no euro-area series for C301
  (building of ships and boats); the API returned no data for it.
- Hull steel is mostly steel and labour. Steel prices moved more than C30: the euro-area basic-metals index (C24)
  went from 84.8 in 2011 to 110.7 in 2025 (factor 1.305, against 1.211 for C30). The hull rate may be low by a few
  per cent for that reason.
- The US index is applied to one Japanese figure (hatch covers, 2002), for want of a Japanese series. This is
  stated where it is used.

## Main sources

| Ref | Source | What it gives |
|---|---|---|
| H14 | R.G. Hekkenberg, "A building cost estimation method for inland ships", European Inland Waterway Navigation Conference, Budapest, 10-12 September 2014. Delft University of Technology. <https://repository.tudelft.nl/record/uuid:59b327e8-5235-4143-9a4f-774ae88d5514> | A full cost model for European inland ships, 2011 prices, from yard quotations; and Table 1, the cost of an 800 kW pusher (adapted from a 2004 German research-institute report and indexed to 2011) |
| H13 | R.G. Hekkenberg, *Inland Ships for Efficient Transport Chains*, PhD thesis, Delft University of Technology, 2013, ISBN 978-94-6186-099-6. <https://repository.tudelft.nl/file/File_abc36303-5601-40fe-8c6f-93131d1de081> | The class-rule steel weight figure for shallow inland hulls |
| CC21 | CCNR, *Study on financing the energy transition towards a zero-emission European IWT sector. Assessment of technologies in view of zero-emission IWT, Edition 2* (Research Question C), July 2021. <https://www.ccr-zkr.org/sites/default/files/2026-03/Deliverable_RQ_C_Edition2.pdf> | Price of a Stage V diesel engine per kW, and its install cost |
| DB13 | K. De Baere, H. Verstraelen, P. Rigo et al., "Study on alternative approaches to corrosion protection of ballast tanks using an economic model", *Marine Structures* 32 (2013) 1-17. Author copy: <https://orbi.uliege.be/bitstream/2268/147942/1/1-s2.0-S0951833913000178-main.pdf> | Newbuilding coating cost per m2; newbuilding steel cost per tonne |
| J02 | Japan, "FSA study on bulk carrier safety", IMO document MSC 75/5/2, Annex 7, 2002. <https://www.mlit.go.jp/english/maritime/bcfsa/msc75/annex7.pdf> | Hatch cover replacement cost and steel weight; hold paint cost per m2 |
| CE04 | US Army Corps of Engineers, Economic Guidance Memorandum 05-06, "Shallow Draft Vessel Operating Costs, Fiscal Year 2004", 30 November 2004. <https://planning.erdc.dren.mil/toolbox/library/EGMs/egm05-06.pdf> | US barge and towboat replacement costs; overhead and builder's margin |
| AP24 | G. Alblas and J. Pruijn, "Are current shipbuilding cost estimation methods ready for a sustainable future?", *International Shipbuilding Progress*, 2024, DOI 10.3233/ISP-230009. <https://repository.tudelft.nl/file/File_c41daf17-87c0-4e8a-8e9e-9921848d2fc6> | Shipyard profit margin |
| ME26 | The Maritime Executive, "U.S. Grain Exports at Risk From Aging Barge Fleet and High Replacement Cost", November 2026. <https://maritime-executive.com/article/u-s-grain-exports-at-risk-from-aging-barge-fleet-and-high-replacement-cost> | Price of a new US inland hopper barge (trade press) |
| MR77 | Maritime Reporter, 15 August 1977, p. 9 (a builder's specification table for a 195 x 35 x 12 ft hopper barge). <https://magazines.marinelink.com/Magazines/MaritimeReporter/19770815/page/9> | Steel weight of a US jumbo hopper barge |
| TN22 | *Methanol feasibility study, WP-3 pusher*, research report 000-033 rev. A, 2022-10-31, published in the TNO repository. <https://publications.tno.nl/publication/34641981/fApB9j/tno-2022-methanol.pdf> | Steel weight of a built Rhine pusher, from the yard |
| SB98 | H. Schneekluth and V. Bertram, *Ship Design for Efficiency and Economy*, 2nd edition, Butterworth-Heinemann, 1998, ISBN 0750641339, p. 151-154 | Steel weight per unit volume by ship type (Harvald and Jensen) |
| WG77 | D.G.M. Watson and A.W. Gilfillan, "Some ship design methods", *Transactions of the Royal Institution of Naval Architects*, 1977 | Steel weight by equipment numeral, with a K factor by ship type |

Licence note: we take numbers as facts, with full attribution. TN22 carries a copyright notice that forbids
disclosure without approval; we use two weights from it as facts and copy no text or figure. The maintainer should
confirm this reading before the weights go into code.

## Results

| Key | Value | Unit | Basis | Section |
|---|---|---|---|---|
| hull_steel_rate | 3,760 | USD/t | cited: H14 | 1 |
| hatch_cover_rate | 3,140 | USD/t | cited: J02 (per m2 also given) | 2 |
| bulk_outfit_rate | 20,160 | USD/t | cited: H14 formula at W = 20 t; weak, see 3 | 3 |
| hold_coating_rate | 55 | USD/m2 | cited: DB13 | 4 |
| tug_hull_steel_rate | 4,420 | USD/t | derived: H14 hull rate x Kerlen man-hour ratio | 5 |
| propulsion_rate_per_kw | 755 | USD/kW | cited: CC21 + H14 | 6 |
| wheelhouse_accom_lump | 369,000 | USD | cited: H14 Table 1 | 7 |
| tug_outfitting_lump | 369,000 | USD | cited: H14 Table 1 | 7 |
| yard_margin_fraction | 0.10 | fraction | cited: H14, CE04, AP24 | 8 |
| delivery_lump | 200,000 | USD | PLACEHOLDER | 9 |
| pusher steel mass | 0.15 x L x B x D | t | cited: H13 | 10 |

## 1. Hull steel, per tonne (hull_steel_rate)

**Question:** What does fabricated hull steel cost per tonne for an inland or coastal dry-bulk barge, and in which
region and year?

**Answer:** about **3,760 USD/t** at 2025 prices, for a European inland yard. Asian yards are cheaper; see the gap
below.

- H14, "Hull": "Commonly accepted values are in the range of 2.5 to 3 €/kg of steel weight." **cited.** Region:
  European (Dutch market) inland ships. Price year: 2011 ("All costs are expressed in 2011 values").
- The same paper backs this with a man-hour rule (Kerlen 1981): man-hours per tonne
  k = 45.36 (LBD/1000)^-0.115 x 0.866 / CB^(1/3). It is tuned with "a man-hour cost of 45 €/h, and a steel price of
  950 €/ton" to match the 2.5-3 €/kg range. **cited.**
- The 2.5-3 €/kg range comes from "private conversations with shipyards and owners" (footnote 1). It is a market
  rule of thumb, not one contract.
- **derived:** mid-point 2,750 EUR/t (2011) x 1.368 = **3,760 USD/t** (2025).

Second sources (c3, tolerance 30 per cent after escalation):

| Source | Figure | 2025 USD/t | Gap to 3,760 |
|---|---|---|---|
| DB13, Table 4 (European newbuilding, 2011 basis) | "New building in grade A 3150 €/t", set as 3.5 x the steel price | 3,150 x 1.368 = 4,310 | +15 % |
| ME26 + MR77 (US inland yard, 2026) | "A new inland hopper barge now costs roughly $1 million or more"; "Steel Weight 266.4 T" | 1,000,000 / (266.4 short t x 0.9072) = 4,140 | +10 % |
| J02, Table 2.1 (Japanese seagoing yard, about 2002) | "Material 600 [US$/ton]", "Work 300 [US$/ton]" for new building | 900 x 1.787 = 1,610 | -57 % |

- The US figure is a whole-barge price (covers and outfit included) over a 1977 steel weight, so it is an upper
  bound on the hull rate. We assume "T" in MR77 means short tons (US practice).
- **Gap named:** J02 is a large-yard seagoing figure for added steel only, not a whole hull. Published estimates
  for Asian barge yards are also far below the European figure: an Indonesian study prices a 300 ft coal barge at
  "Rp. 27.108.477.863,00" for a lightweight of "1296,910 ton" (Silalahi, Yudo and Budiarto, *Jurnal Teknik
  Perkapalan* 4(1), Universitas Diponegoro, 2016, p. 136-137,
  <https://ejournal3.undip.ac.id/index.php/naval/article/download/13598/13152>), about 20.9 million rupiah per
  tonne in 2016. We did not convert it with a cited exchange rate, so it is context only.
- **Open question:** in which region will the hulls be built? For a yard in Asia, a yard quote may come in at half
  the European rate or less.

## 2. Hatch covers (hatch_cover_rate)

**Question:** What do hatch covers for covered-hold barges cost, per tonne or per m2 of opening?

**Answer:** about **3,140 USD per tonne** of hatch cover (seagoing steel covers), or **about 130 USD per m2** of
opening for inland covers on a 10 m wide hold.

Per tonne:

- J02, Table 2.3.1, "Steel weight and Cost for Reinforcement of Hatch Cover", replacement case: Panamax "Steel
  weight [ton] ... 66", "Total [$] ... 115,988". **cited.** Region: Japan. Price year: about 2002 (the date of
  the IMO document; the table gives none).
- **derived:** 115,988 / 66 = 1,757 USD/t. The Capesize, Handy and Small-Handy columns give 1,742 to 1,777 USD/t.
  1,757 x 1.787 (US shipbuilding index, used as a proxy) = **3,140 USD/t** (2025).
- These are heavy seagoing steel covers on bulk carriers. Barge covers (lift, rolling or sliding covers) are lighter,
  and the cost per tonne may be higher.

Per m2 of opening (inland):

- H14, "Hatch covers": "the cost of hatch covers is estimated at € 24 * Lhold * Bhold^1.6". **cited.** It follows
  the trend of Schneekluth and Bertram (price linear in length, to the power 1.6 in width). Price year 2011. Units
  of L and B are not stated; we read them as metres.
- **derived:** per m2 of opening = 24 x B^0.6 EUR. For B = 10 m: 95.5 EUR (2011) x 1.368 = **131 USD/m2**. For
  B = 8 m: 114 USD/m2; for B = 12 m: 146 USD/m2.

Cross-check: CE04, Table 2, gives a FY2004 replacement cost of "$280,110" for a 195 x 35 x 12 ft open hopper and
"$322,110" for the same size covered hopper. **cited.** The difference, 42,000 USD (2003 cost levels), is the
price of the covers as fitted; the memo gives no cover area or weight. x 1.698 (2003 to 2025) = about 71,000 USD per
barge.

**Open question:** what cover type (lift, rolling, folding) and what mass per m2? With a cover mass per m2 from the
design, the per-tonne and per-m2 figures can be checked against each other.

## 3. Hold and deck outfit (bulk_outfit_rate)

**Question (first part):** What does hold and deck outfit cost per tonne?

**Answer:** no source gives a per-tonne rate for barge outfit. The one published rule is for motor ships, and it gives
a high per-tonne figure.

- H14, "Outfitting": "the cost of outfitting is estimated at € 40000 * W2/3, with W, expressed in tons". **cited.**
  W is the outfit weight, taken separately for the fore and aft ship of a motor ship. Price year 2011.
- **derived:** per tonne = 40,000 x W^(-1/3) EUR. At W = 20 t: 14,740 EUR/t (2011) x 1.368 = **20,160 USD/t**. At
  W = 10 t: 25,400 USD/t; at W = 50 t: 14,850 USD/t.
- The rule includes piping and systems that an unmanned dry-bulk barge does not have. For a barge, whose outfit is
  mostly bollards, fairleads, ladders, railings and manholes, the true rate is probably much lower.
- CE04 says US barge costs handle "kevils, chocks, manholes, hatches, pumps, piping, etc." "as a percentage or
  specific increase to hull steel cost", but it does not give the percentage. **cited**, no value.
- **Recommendation for the code lane:** wire the formula (40,000 x W^(2/3) EUR 2011, x 1.368 for USD 2025), not a
  flat rate, or treat the YAML value as weak.

**Open question:** what does a yard charge per tonne for the deck and hold fittings of an unmanned barge?

## 4. Hold coating (hold_coating_rate)

**Question (second part):** What coating rate per m2 applies to a dry-bulk hold?

**Answer:** about **55 USD/m2** for a full epoxy system at newbuilding. The one hold-specific figure is far lower and
leaves out surface preparation.

- DB13, Table 4: "Initial coating PSPC15 40 €/m2". **cited.** This is a ballast-tank epoxy to the IMO performance
  standard (PSPC), at newbuilding, for a European build. The steel prices in the paper are 2009 and the exchange rate
  is of April 2011; we take 2011 as the price year.
- **derived:** 40 x 1.368 = **55 USD/m2** (2025).
- Second source: J02, Table 2.1, for added hold area at newbuilding: "Paint 2.883 [US$/m2]", "Paint work 4.272
  [US$/m2]", "Incidental 1.961 [US$/m2]". **cited.** Sum 9.12 USD/m2 (about 2002) x 1.787 = 16 USD/m2 (2025).
- **Gap named:** J02 covers only added area on a large Japanese bulk carrier line and has no blasting at
  newbuilding. A ballast-tank PSPC system is more demanding than a hold coating. The true hold rate is likely between
  the two. We propose the higher figure.

**Open question:** what coating system will the hold get (abrasion-resistant epoxy, or a shop primer only), and
what does the yard charge per m2 including blasting?

## 5. Pusher hull steel (tug_hull_steel_rate)

**Question:** does a pusher hull cost more per tonne than a barge hull?

**Answer:** yes, by about 17 per cent on the published man-hour rule: **4,420 USD/t**.

- The H14 man-hour rule (section 1) gives more man-hours per tonne for a smaller and finer hull. **cited.**
- **derived:** for a barge of 76 x 11.4 x 3.5 m, CB 0.90: 35.8 man-hours per tonne, 2,562 EUR/t. For a pusher of
  30 x 10 x 2.5 m, CB 0.70: 45.7 man-hours per tonne, 3,008 EUR/t. Ratio 1.174. 3,760 x 1.174 = **4,420 USD/t**.
- The rule was fitted for LBD of 20,000 to 100,000 m3 (seagoing cargo ships). Both hulls here are smaller, so this is
  an extrapolation. The ratio is more reliable than the absolute values.

## 6. Propulsion machinery (propulsion_rate_per_kw)

**Question:** What does diesel propulsion machinery (engines, gearboxes, shafting, propellers in nozzles) cost per
kW installed for a twin-screw pusher of about 500 to 1,500 kW?

**Answer:** about **755 USD per kW** installed, for 2 x 500 kW. Nozzles are not costed separately in any source.

| Part | Figure | Source | 2025 USD/kW |
|---|---|---|---|
| Main engine, Stage V | "Stage V+. Euro VI € 375" per kW, 2021 | CC21, Table 15 (price for 2020-2050, min, avg and max all 375) | 375 x 1.267 = 475 |
| Gearbox | "this brings cost of the gearbox to roughly 40 €/kW", 2011 | H14, "Propulsion & manoeuvring" | 40 x 1.368 = 55 |
| Propeller and shafting | "65 €/kW for a fixed pitch propeller at 250 rpm", 2011 | H14, same place | 65 x 1.368 = 89 |
| Rudders and steering gear | "€ 50.000 is added for rudders and steering machines", per propeller, 2011 | H14, same place | 2 x 50,000 / 1,000 kW x 1.368 = 137 |
| **Total** | | | **755** |

- The engine install cost is extra: CC21, Table 16, "Installation Diesel engine 20,000" EUR per vessel (2021),
  about 25,000 USD in 2025. It is small next to the total, and the yard margin covers it.
- Scale: H14 gives the whole drive train as C = N x 1086 x P^0.82 EUR (2011), with N propellers and P kW per
  propeller. The cost per kW falls slowly with size. At 2 x 750 kW it is about 8 per cent lower per kW than at
  2 x 500 kW.

Second sources (c3):

| Source | 2025 USD/kW | Gap to 755 |
|---|---|---|
| H14 drive-train formula at 2 x 500 kW, plus rudders: (2 x 1086 x 500^0.82 + 100,000) EUR 2011 x 1.368 / 1,000 | 622 | -18 % |
| H14, Table 1, pusher, "Propulsion cost" 0.62 M€ for "Pinst ... 800" kW (2011 values) | 0.62 M / 800 x 1.368 = 1,060 | +40 % |

- **Gap named:** the Table 1 figure is a whole "propulsion cost" from a 2004 report, indexed to 2011. It probably
  includes installation, nozzles, controls and steering, which the part-by-part sum leaves out. The H14 formula
  uses an older engine price (about 220 EUR/kW in 2011) from before Stage V.

**Open question:** what do nozzles, flanking rudders and the control system add? A propulsion package quote for the
chosen power would settle it.

## 7. Pusher wheelhouse, accommodation and outfit (wheelhouse_accom_lump, tug_outfitting_lump)

**Question:** What lump sums apply to a pusher's wheelhouse, accommodation and outfit?

**Answer:** about **369,000 USD** each, from one published pusher cost breakdown.

- H14, Table 1, pusher column (20 x 8 m, 1.4 m draught, 800 kW, "2011 values"): "Other equipment cost ... 0.27"
  M€; "Elec., navigation, accomm. cost ... 0.27" M€. **cited.** The table is adapted from a 2004 German
  research-institute report and indexed to 2011 with the OECD producer price index.
- **derived:** 0.27 M€ x 1.368 = **369,000 USD** for each lump.
- wheelhouse_accom_lump takes the "Elec., navigation, accomm." line. It includes the electrical system, so it is
  broader than wheelhouse and accommodation alone.
- tug_outfitting_lump takes the "Other equipment" line. The paper does not say what it holds.
- Check from the H14 model rules: "Miscellaneous ... Various items €100.000" (wheelhouse, masts, class, software),
  plus "Raisable wheelhouse €65.000", plus accommodation at "600 €/m2". With 80 m2 of accommodation (our
  assumption) this is 213,000 EUR (2011), or 291,000 USD (2025): 21 per cent below 369,000, and without the
  electrical system.

**Open question:** crew size, accommodation area and wheelhouse type (fixed or raisable) drive these lumps. A yard
quote for the chosen layout would settle them.

## 8. Yard margin (yard_margin_fraction)

**Question (first part):** What yard margin (engineering, class, trials, margin) is usual for a new-build barge and
pusher?

**Answer:** **0.10** of the subtotal.

- H14: "a 5% margin for the yard is included in the cost of the ship". **cited.** H14 also adds "general object
  cost" (acquisition, overhead and engineering) of "15% of the labour cost for the building of the ship's hull".
  **cited.** Hull labour is about 1,610 of 2,560 EUR per tonne in the H14 rule (section 1), so this is about 9 per
  cent of the hull cost and less of the whole ship.
- CE04: "estimated costs include an overhead of 15% on materials, 100% on labor, and a 10% builder's margin".
  **cited.** US barges, 2003 cost levels.
- AP24 quotes "a 2–6% profit margin" for European shipyards from a 2009 competitiveness study. **cited.**
- **derived:** the OVD rates above already include yard overhead (the H14 man-hour cost "includes indirect cost").
  What remains is engineering, class and trials (about 4-5 per cent of the ship on the H14 rule) plus profit and risk
  (2-6 per cent, or 5 per cent in H14). Total about **0.10**, which matches the CE04 builder's margin.

## 9. Delivery (delivery_lump)

**Question (second part):** What delivery allowance is usual for a new-build barge and pusher?

**Answer:** **PLACEHOLDER.** No public source gives a delivery cost.

- The CCNR report *Shipbuilding in inland navigation* (2026) says that hulls built in China and eastern Europe "are
  usually delivered to the Netherlands by shipbrokers", that China-built hulls need "two to four months" for
  transport, and that they "are now routed around South Africa". It gives no cost.
  <https://www.ccr-zkr.org/sites/default/files/2026-03/Report_Shipbuilding_in_inland_navigation_en.pdf>
- No ocean tow, heavy-lift or semi-submersible rate for barges was found in an open source.
- **Stand-in:** 200,000 USD per unit, the value in `examples/barge_cost_rates.example.yaml`. It has no source.

**Open question:** from which yard to which river, and by what means (wet tow, deck cargo on a heavy-lift ship,
or build near the river)? A freight or towage quote for that route, per barge and per pusher, would settle it.

## 10. Pusher steel mass from length, beam and depth

**Question:** How should a pusher's hull steel mass be estimated from its length, beam and depth, and from which
published method?

**Answer:** use **W = 0.15 x L x B x D** (t, m), the class-rule figure for inland hulls up to 3.7 m deep. It is the
simplest method that fits the one built pusher we found within 10 per cent.

Methods found:

| Method | Formula and coefficient | Source | Range |
|---|---|---|---|
| A. Inland class-rule figure | W = 0.15 L B D for D <= 3.7 m; 0.1 L B D for deeper hulls | H13, p. 57: "Germanischer Lloyd [2006, Pt B, Ch 4, Sec 2, par 5.2] states a steel weight of 0.15 * LBD for vessels with a depth of 3.7 m or less". p. 76 adds "irrespective of ship type". **cited** | Inland vessels; any type |
| B. Harvald and Jensen, steel per unit volume | W = L B D_A C_s; C_s = C_so + 0.064 e^-(0.5u + 0.1u^2.45); u = log10(displacement / 100 t); D_A = D + deckhouse volume / deck area | SB98, p. 151-154: tugs C_so = 0.0892 t/m3. Read through a web copy of the book; check against a library copy | Danish-built ships 1960-1990, "10% accuracy" |
| C. Watson and Gilfillan, equipment numeral | W7 = K E^1.36; E = L(B+T) + 0.85 L(D-T) + 0.85 sum(l1 h1) + 0.75 sum(l2 h2); W = W7 [1 + 0.5 (CB' - 0.70)] | WG77, Table III: tugs K = 0.044, 350 < E < 450. Read through an OCR scan at <https://www.slideshare.net/slideshow/paper-21-47986313/47986313>; the table rows had to be matched by hand | E 350-450 only |

Check against a built pusher:

- TN22, Table 2-1, the existing reference pusher: "Loa [m] 40.00", "Bmld [m] 15.00", "D [m] 2.75". Table 2-7:
  "Weight hull + deckhouse fixed [ton] 270"; "Total steel weight [ton] 360". The steel weight was "provided by the
  yard". **cited.**
  The 90 t difference is a separate liftable deckhouse.
- **derived:** method A: 0.15 x 40 x 15 x 2.75 = 248 t, **-8 %** against 270 t. Method B, with an assumed 300 m3
  deckhouse: about 244 t, -10 %. Method C (E about 705, outside its range): about 355 t, +31 %.
- H13, Table 3-3, p. 34, compares the Watson and Gilfillan method (coaster, bulk, container and tanker K values)
  with the bare-hull steel of three built inland ships: it over-predicts every one, by 23 to 55 per cent. "the
  structural weight is always overestimated". **cited.**

**Open questions:** method A is not specific to pushers, and the check rests on one vessel. A pusher has more
internal structure per m3 (engine room, push knees, fenders) than a cargo hull. A second built pusher with a known
steel weight would test the 0.15 coefficient.

## Gaps and next steps

- **Delivery:** no public figure (section 9).
- **Barge outfit:** only a motor-ship rule (section 3).
- **Nozzles:** no public price per kW (section 6).
- **Asian yard rates:** only one Indonesian study, in rupiah, not converted (section 1).
- **Pusher steel method:** one built pusher to check against (section 10).
- Sources not reached: the 2014 Danube vessel study full report (404 at the publisher; an archive copy was read by
  a helper for convoy prices only); a 1989 *International Shipbuilding Progress* paper on design models for
  push-towed barges up to 850 DWT, which may have a pusher steel regression (publisher returned 403).
