import {useEffect, useState} from "react";
import getRecFile from "./util/getRecFile.ts";
import {reconstruct, Root} from "./util/fs/fs_nodes.ts";

function App() {
  const [root, setRoot] = useState<Root>()

  useEffect(() => {
      const getData = async () => {
          const file = await getRecFile()
          const lines = file.split("\n");
          const metadata = JSON.parse(lines[0].replace("\n", "\\n")
              .replace("\t", "\\t"));

          const root = reconstruct(metadata.files)
          setRoot(root)
      }

      getData()
  }, [])

  return (
    <>
      {
          root && (
              <>
                  <p>{root.name}</p>
                  <p>{root.path}</p>
              </>
          )
      }
    </>
  )
}

export default App
