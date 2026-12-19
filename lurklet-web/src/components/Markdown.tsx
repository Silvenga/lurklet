import { cn } from "cn";
import { createContext, use } from "react";
import ReactMarkdown, { type Components } from "react-markdown";
import type {
  Markdown as MarkdownValue,
  MarkdownMedia,
} from "@/clients/lurklet-api/generated/types.gen";
import { MarkdownLink } from "@/components/markdown/MarkdownLink";
import { MarkdownSpoiler } from "@/components/markdown/MarkdownSpoiler";
import { remarkGfmParse } from "@/components/markdown/remark-gfm-parse";
import { remarkMedia } from "@/components/markdown/remark-media";
import { remarkRedditAutolinks } from "@/components/markdown/remark-reddit-autolinks";
import { remarkRedditHeadings } from "@/components/markdown/remark-reddit-headings";
import { remarkRedditSpoilers } from "@/components/markdown/remark-reddit-spoilers";
import { remarkRedditStrikethrough } from "@/components/markdown/remark-reddit-strikethrough";
import { remarkRedditSuperscript } from "@/components/markdown/remark-reddit-superscript";
import { Media } from "@/features/media/components/Media";
import { Video } from "@/features/media/components/Video";

const MediaContext = createContext<ReadonlyMap<string, MarkdownMedia>>(new Map());

const COMPONENTS: Components = {
  a: MarkdownLink,
  img: Media,
  video: ({ node }) => {
    const references = use(MediaContext);
    const id = node?.properties["data-video-id"];
    const asset = typeof id === "string" && references.get(id);
    return asset && asset.kind === "video" ? (
      <Video
        lazy
        sources={asset.sources}
        posterUrl={asset.posterUrl}
        width={asset.width}
        height={asset.height}
      />
    ) : (
      <Media kind="video" />
    );
  },
  span: ({ node, children, ...props }) =>
    node?.properties["data-reddit-spoiler"] ? (
      <MarkdownSpoiler>{children}</MarkdownSpoiler>
    ) : (
      <span {...props}>{children}</span>
    ),
};

export function Markdown({ value, className }: { value: MarkdownValue; className?: string }) {
  const references = new Map(value.media.map((asset) => [asset.id, asset]));
  return (
    <div className={cn("prose dark:prose-invert wrap-anywhere", className)}>
      <MediaContext value={references}>
        <ReactMarkdown
          remarkPlugins={[
            remarkGfmParse,
            remarkRedditHeadings,
            remarkRedditSpoilers,
            remarkRedditSuperscript,
            remarkRedditAutolinks,
            remarkRedditStrikethrough,
            [remarkMedia, references],
          ]}
          components={COMPONENTS}
        >
          {value.content}
        </ReactMarkdown>
      </MediaContext>
    </div>
  );
}
