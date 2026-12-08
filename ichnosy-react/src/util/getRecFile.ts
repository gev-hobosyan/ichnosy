export default async function getRecFile() {
    const response = await fetch("./src/assets/recording.ichn")

    return await response.text()
}