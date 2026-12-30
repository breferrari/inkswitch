// What the owner has picked and answered, and what may follow from it. It draws nothing and knows no reader.

export const UNSURE = "I can't tell";

/** Nothing is picked yet. */
export const nothing = () => ({ brand: null, model: null, said: null });

/** Another brand drops the model, and another model drops the answer: it was given for the one before. */
export const withBrand = (_, brand) => ({ ...nothing(), brand });
export const withModel = (picked, model) => ({ ...picked, model: model.works && model.brand === picked.brand ? model : null, said: null });
export const withAnswer = (picked, said) => ({ ...picked, said });

/** What the owner can say when asked which reader it is. None if nothing else looks like the picked model. */
export const answers = (model) => (model.questions.length ? [model.name, ...model.questions.map((other) => other.model), UNSURE] : []);

/** Whether the page may connect. The checks of a reader cannot tell some models apart, so there the answer has to be the picked one. */
export const mayConnect = ({ model, said }) => Boolean(model?.works) && (model.questions.length === 0 || said === model.name);
