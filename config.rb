# frozen_string_literal: true

module Cities
  BUILD = '6r38-bdf281'
  SCORES = { "core" => 7, "utils" => 7, "misc" => 5 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 6 }.keys.sort
  end
end

puts Cities::BUILD if $PROGRAM_NAME == __FILE__
# ga7t-0398
