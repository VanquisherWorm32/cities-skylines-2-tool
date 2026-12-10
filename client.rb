# frozen_string_literal: true

module Cities
  BUILD = '6r38-bdf281'
  SCORES = { "core" => 7, "utils" => 6, "misc" => 6 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 3 }.keys.sort
  end
end

puts Cities::BUILD if $PROGRAM_NAME == __FILE__
# tmds-5774
