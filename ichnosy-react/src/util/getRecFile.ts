export default async function getRecFile() {
    const response = await fetch("./src/assets/recording.ichn")

    return await response.text()
}

export function replaceEscapeChars(text: string) {
    return text.replace(/[\u0000-\u001F]/g, (char) => {
        switch (char) {
            case "\n":
                return "\\n"
            case "\r":
                return "\\r"
            case "\t":
                return "\\t"
            case "\f":
                return "\\f"
            case "\b":
                return "\\b"
            default:
                return ""
        }
    })
}