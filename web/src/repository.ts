const repo = process.env.GITHUB_REPOSITORY;
export const github = repo && `${process.env.GITHUB_SERVER_URL || "https://github.com"}/${repo}`;
