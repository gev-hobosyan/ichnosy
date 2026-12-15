export default function getVisualLength(text: string) {
    if (!text) return 0;

    return text.replaceAll("\t", " ".repeat(4)).length;
}