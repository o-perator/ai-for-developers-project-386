FROM node:22-bookworm-slim AS frontend-build

WORKDIR /app/frontend

COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci

COPY frontend/ ./
ARG VITE_API_URL=
ENV VITE_API_URL=${VITE_API_URL}
RUN npm run build

FROM rust:1.85-slim-bookworm AS backend-build

WORKDIR /app/backend

COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

WORKDIR /app

COPY --from=backend-build /app/backend/target/release/calendar-api /usr/local/bin/calendar-api
COPY --from=frontend-build /app/frontend/dist /app/frontend

ENV HOST=0.0.0.0
ENV FRONTEND_DIR=/app/frontend
ENV PORT=3000

EXPOSE 3000

ENTRYPOINT ["calendar-api"]
