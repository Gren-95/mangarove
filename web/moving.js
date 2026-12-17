"use strict";
// Moving a title to another source.
actions.moveFrom = async (button) => {
  await send("/api/move", { from: +button.dataset.moveFrom, to: +button.dataset.moveTo });
  location.replace(`/m/${button.dataset.moveTo}`);
  return "keep";
};
