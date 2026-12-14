from fastapi import FastAPI
from adaption import Adaption

client = Adaption()
app = FastAPI()


@app.get("/health")
async def root():
    return {"message": "Backend is healthy"}


@app.post("/explain")
def explain():
    r = client.responses.create(
        model="qwen3.5-397b",
        instructions="",
        input="Bonjour peut tu te présenter et me dire ce que tu sais faire ?",
    )
    return {"explication": r.output_text}
