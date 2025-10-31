import { Book } from "@/services/api/books";
import { Id } from "@/services/api/database";
import { Review } from "@/services/api/reviews";

export function ReviewSection(props: { book: Book; reviews: Review[] }) {
  return (
    <section className="mt-10 flex flex-col gap-4">
      <WriteReview book_id={props.book.id} />

      {/* Reviews */}
      <div className="flex flex-col gap-4">
        {props.reviews.map((review) => (
          <ReviewItem {...review} key={review.id} />
        ))}
      </div>

      {/* Load More */}
      <div className="px-6 py-4 grid place-items-center gap-4 bg-white/10 rounded-md shadow-md">
        <button className="px-4 py-2 font-semibold text-sm bg-purple-800 rounded-md hover:bg-purple-600">Load Mored</button>
      </div>
    </section>
  );
}

export interface ReviewItemProps {
  id: string;
  user_id: string;
  user_name: string;
  user_img: string;
  review: string;
  created_at: string;
}

export function ReviewItem(props: ReviewItemProps) {
  return (
    <div className="px-6 py-4  bg-white/10 rounded-md shadow-md" id={`reviewitem-${props.id}`}>
      {/* ReviewUser */}
      <div className="flex itmes-center gap-4">
        {/* ReviewUserAvater */}
        <div className="flex-none h-10 aspect-square bg-white/10 border-2 border-white/20 rounded-full"></div>

        {/* ReviewUserInfo */}
        <div className="">
          <h3 className="text-sm font-semibold">{props.user_name}</h3>
          <span className="text-sm text-white/70">{props.created_at}</span>
        </div>
      </div>

      {/* ReviewContent */}
      <p className="mt-4 pl-14 text-sm text-white/90">{props.review}</p>
    </div>
  );
}

export function WriteReview(_props: { book_id: Id }) {
  return (
    <form className="px-6 py-4 flex items-start gap-4 bg-white/10 rounded-md shadow-md">
      <div className="flex-none h-10 aspect-square bg-white/10 border-2 border-white/20 rounded-full"></div>

      <textarea
        className="w-full min-h-[2.5rem] h-10 max-h-[10rem] py-2 bg-transparent outline-none"
        name="review"
        placeholder="Write a review on this book..."
      ></textarea>

      <button className="flex-none px-4 py-2 font-semibold text-sm bg-purple-800 rounded-md hover:bg-purple-600" type="submit">
        Review
      </button>
    </form>
  );
}
