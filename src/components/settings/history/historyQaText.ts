export interface QaPair {
  question: string;
  answer: string | null;
}

const qaBlockPattern = /---\s*Q:\s*([\s\S]*?)\s*A:\s*([\s\S]*?)\s*---/g;

export const parseQaPairs = (transcriptionText: string): QaPair[] => {
  const pairs: QaPair[] = [];
  const regex = new RegExp(qaBlockPattern);
  let match = regex.exec(transcriptionText);
  while (match) {
    pairs.push({
      question: match[1].trim(),
      answer: match[2].trim(),
    });
    match = regex.exec(transcriptionText);
  }
  return pairs;
};

export const extractTranscriptText = (
  transcriptionText: string,
  qaPairsLength: number,
): string => {
  if (qaPairsLength === 0) {
    return transcriptionText.trim();
  }

  return transcriptionText
    .replace(new RegExp(qaBlockPattern), "")
    .replace(/\n{3,}/g, "\n\n")
    .trim();
};
