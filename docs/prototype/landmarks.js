// [kind, longitude, latitude, name, widest view (degrees) at which it is named]
// Earlier entries get their names first where space is short. Coordinates are approximate.
window.LANDMARKS = [
  ["peak", 35.857, 33.416, "Mount Hermon", 16],
  ["peak", 44.30, 39.70, "Ararat", 40],
  ["pyramids", 31.13, 29.98, "Pyramids", 40],
  ["city", 36.30, 33.51, "Damascus", 24],
  ["city", 43.15, 36.36, "Nineveh", 30],
  ["ziggurat", 46.10, 30.96, "Ziggurat", 14],
  ["city", 35.44, 31.87, "Jericho", 9],
  ["peak", 33.975, 28.54, "Mount Sinai (trad.)", 18],
  ["peak", 35.03, 32.73, "Mount Carmel", 11],
  ["peak", 35.39, 32.687, "Mount Tabor", 9],
  ["peak", 35.73, 31.767, "Mount Nebo", 9],
  ["peak", 35.265, 32.19, "Mount Gerizim", 3.3],
  ["peak", 35.29, 32.245, "Mount Ebal", 3.3],
  ["cedar", 36.05, 34.25, "Cedars of Lebanon", 14],
  ["oak", 35.085, 31.56, "Oaks of Mamre", 6],
  ["well", 34.80, 31.215, "Wells", 6],
  ["palms", 35.39, 31.46, "En Gedi", 9],
  ["palms", 34.42, 30.65, "Kadesh Barnea", 14],
  ["palms", 30.85, 29.40, "Faiyum", 16],
  ["palms", 38.27, 34.56, "Tadmor oasis", 30],
  ["palms", 33.62, 28.70, "Feiran oasis", 12],
  ["palms", 39.87, 29.81, "Dumah", 30],
  ["palms", 38.55, 27.63, "Tema", 34],
  ["city", 35.20, 33.27, "Tyre", 11],
  ["city", 35.37, 33.56, "Sidon", 11],
  ["city", 34.45, 31.50, "Gaza", 10],
  ["city", 35.57, 33.02, "Hazor", 6],
  ["city", 35.78, 35.60, "Ugarit", 18],
  ["city", 36.80, 35.80, "Ebla", 18],
  ["city", 40.89, 34.55, "Mari", 30],
  ["city", 43.26, 35.46, "Ashur", 24],
  ["city", 48.25, 32.19, "Susa", 34],
  ["city", 31.31, 30.13, "On", 8]
];

// Ancient ways, drawn faintly. Their courses are approximate.
window.ROADS = [
  ["Way of the Sea", [[31.6,30.6],[32.35,30.9],[33.0,31.02],[33.8,31.08],[34.45,31.48],[34.75,31.9],[34.95,32.42],[35.18,32.58],[35.45,32.82],[35.57,33.02],[35.85,33.2],[36.3,33.5]]],
  ["King's Highway", [[34.98,29.56],[35.45,30.33],[35.7,31.18],[35.8,31.72],[35.93,31.95],[36.1,32.6],[36.3,33.5]]],
  ["Ridge Route", [[34.8,31.25],[35.1,31.54],[35.2,31.7],[35.23,31.78],[35.22,31.93],[35.28,32.21],[35.3,32.46],[35.18,32.58]]],
  ["Caravan road", [[36.3,33.5],[38.27,34.56],[40.89,34.55],[43.26,35.46],[43.15,36.36]]]
];

// Sandy and stony country: [longitude, latitude, spread east-west, spread north-south, marks]
window.DESERTS = [
  [39,32.5,3,2,420],[42,28,5,3,650],[33.8,29.6,1,1,150],[34.7,30.4,.55,.65,110],
  [28,27,3.5,3.5,450],[33,26.5,.8,2.5,130],[41,33.5,2,1.2,150],[55,32,3,2,200]
];
