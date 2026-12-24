// L'ordre des personnages après un glisser-déposer. Fonction pure, vérifiée
// par order.test.ts (`npm test`).

/**
 * Reporte le nouvel ordre des lignes affichées (`shown`) dans `order`, qui
 * contient aussi les personnages absents. On réutilise les mêmes places
 * (« slots ») qu'avant, triées : les personnages absents ne bougent pas.
 */
export function reorder(order: readonly string[], shown: readonly string[]): string[] {
  const known = shown.filter((name) => order.includes(name));
  const slots = known.map((name) => order.indexOf(name)).sort((a, b) => a - b);
  const result = [...order];
  slots.forEach((slot, i) => (result[slot] = known[i]));
  return result;
}
