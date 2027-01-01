// What the owner has picked, and what may follow from it. It draws nothing and knows no reader.

/** Nothing is picked yet. */
export const nothing = () => ({ brand: null, model: null });

/** Another brand drops the model. The only one of a brand is picked with it. */
export function withBrand(models, brand) {
  const its = models.filter((model) => model.brand === brand);
  return { brand, model: its.length === 1 ? its[0] : null };
}

/** Each model can be picked, to look at it. */
export const withModel = (picked, model) => ({ ...picked, model: model.brand === picked.brand ? model : null });

/** Whether the page goes on with what is picked. */
export const mayConnect = ({ model }) => Boolean(model?.works);
