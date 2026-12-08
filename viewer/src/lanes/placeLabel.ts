/** Names the measure of something the analysis document places: "m. 14". */
export function placeLabel(place: { measure: string }): string {
  return `m. ${place.measure}`;
}
