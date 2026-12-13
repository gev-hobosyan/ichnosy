export default function getVisualLength(text: string) {
    return text.replaceAll("\t", " ".repeat(4)).length;
}