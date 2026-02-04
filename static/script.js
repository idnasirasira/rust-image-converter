const dropZone = document.getElementById("dropZone");
const fileInput = document.getElementById("fileInput");
const convertBtn = document.getElementById("convertBtn");
const statusDiv = document.getElementById("status");
const fileListDiv = document.getElementById("fileList");
const qualityRange = document.getElementById("qualityRange");
const qualityValue = document.getElementById("qualityValue");

let selectedFiles = [];

// Drag & Drop Handlers
dropZone.addEventListener("click", () => fileInput.click());

dropZone.addEventListener("dragover", (e) => {
    e.preventDefault();
    dropZone.classList.add("dragover");
});

dropZone.addEventListener("dragleave", () => {
    dropZone.classList.remove("dragover");
});

dropZone.addEventListener("drop", (e) => {
    e.preventDefault();
    dropZone.classList.remove("dragover");
    handleFiles(e.dataTransfer.files);
});

fileInput.addEventListener("change", (e) => {
    handleFiles(e.target.files);
});

function handleFiles(files) {
    selectedFiles = Array.from(files).filter((file) =>
        file.type.startsWith("image/"),
    );
    renderFileList();

    if (selectedFiles.length > 0) {
        convertBtn.style.display = "inline-block";
        statusDiv.innerText = `${selectedFiles.length} file(s) selected`;
    } else {
        convertBtn.style.display = "none";
        statusDiv.innerText = "No valid image files selected";
    }
}

function renderFileList() {
    fileListDiv.innerHTML = "";
    selectedFiles.slice(0, 5).forEach((file) => {
        const div = document.createElement("div");
        div.className = "file-item";
        div.innerHTML = `
            <span>
                ${file.name}
                <span class="badge">${(file.size / 1024).toFixed(1)} KB</span>
            </span>
        `;
        fileListDiv.appendChild(div);
    });
    if (selectedFiles.length > 5) {
        const more = document.createElement("div");
        more.className = "file-more-count";
        more.innerText = `...and ${selectedFiles.length - 5} more`;
        fileListDiv.appendChild(more);
    }
}

qualityRange.addEventListener("input", (e) => {
    qualityValue.innerText = `${e.target.value}%`;
});

convertBtn.addEventListener("click", async () => {
    if (selectedFiles.length === 0) return;

    convertBtn.disabled = true;
    statusDiv.innerText = "Processing...";

    const formData = new FormData();
    const quality = qualityRange.value;

    // Choose endpoint based on file count
    let endpoint =
        selectedFiles.length === 1
            ? "/api/convert/single"
            : "/api/convert/bulk";
    endpoint += `?quality=${quality}`;

    selectedFiles.forEach((file) => {
        formData.append(selectedFiles.length === 1 ? "file" : "files", file);
    });

    try {
        const response = await fetch(endpoint, {
            method: "POST",
            body: formData,
        });

        if (!response.ok) {
            let errorMessage = "Conversion failed";
            try {
                const errorData = await response.json();
                if (errorData.error) {
                    errorMessage = errorData.error;
                }
            } catch (e) {
                // If response is not JSON, check status code
                if (response.status === 413) {
                    errorMessage = "File is too large. Maximum limit is 50MB.";
                }
            }
            throw new Error(errorMessage);
        }

        // Handle download
        const blob = await response.blob();
        const url = window.URL.createObjectURL(blob);
        const a = document.createElement("a");
        a.href = url;

        // Get filename from header or default
        const contentDisp = response.headers.get("Content-Disposition");
        let filename = "converted.webp";
        if (contentDisp && contentDisp.includes("filename=")) {
            filename = contentDisp.split("filename=")[1].replace(/"/g, "");
        } else if (selectedFiles.length > 1) {
            filename = "images_converted.zip";
        }

        a.download = filename;
        document.body.appendChild(a);
        a.click();
        document.body.removeChild(a);
        window.URL.revokeObjectURL(url);

        statusDiv.innerText = "Conversion successful! Download started.";
    } catch (error) {
        console.error(error);
        statusDiv.innerText = error.message;
    } finally {
        convertBtn.disabled = false;
    }
});
